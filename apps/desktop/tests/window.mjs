import assert from 'node:assert/strict';
import { spawn, execFileSync } from 'node:child_process';
import { once } from 'node:events';
import { readFile, writeFile } from 'node:fs/promises';
import { createServer } from 'node:net';
import { resolve } from 'node:path';
import { setTimeout as delay } from 'node:timers/promises';
import { temporaryProfile } from './fixtures/profile.mjs';
import { chromium } from 'playwright-core';

await using scratch = await temporaryProfile('window');
const root = scratch.path;
const library = resolve(root, 'library');
const exe = resolve(process.argv[2] || resolve(process.env.CARGO_TARGET_DIR || '../../target', 'debug/weedout.exe'));

// Limit Win32 operations to the process just launched. All key presses use its own WebView.
let automation = process.argv.includes('--uia');
function native(pid, action, handle = 0) {
  return execFileSync('powershell.exe', ['-NoProfile', '-Command', `
    $ErrorActionPreference = 'Stop'
    Add-Type -Name Window -Namespace Test -MemberDefinition '
      [System.Runtime.InteropServices.DllImport("user32.dll")] public static extern IntPtr SetThreadDpiAwarenessContext(IntPtr context);
      [System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr w,[System.Runtime.InteropServices.Out] int[] rect);
      [System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr w,int x,int y,int width,int height,bool paint);
      [System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool IsIconic(IntPtr w);
      [System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool IsZoomed(IntPtr w);
      [System.Runtime.InteropServices.DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr w,int msg,IntPtr wp,IntPtr lp);
    '
    $null = [Test.Window]::SetThreadDpiAwarenessContext([IntPtr](-4))
    $app = Get-Process -Id ${pid}
    if (!${handle}) {
      $deadline = [datetime]::UtcNow.AddSeconds(15)
      while ($app.MainWindowTitle -ne 'Weedout' -and [datetime]::UtcNow -lt $deadline) {
        Start-Sleep -Milliseconds 100
        $app.Refresh()
      }
    }
    $w = if (${handle}) { [IntPtr]${handle} } else { $app.MainWindowHandle }
    if (!$w.ToInt64()) { throw 'No visible window' }
    if ($env:WEEDOUT_TEST_UI) { . $env:WEEDOUT_TEST_UI }
    ${action}
  `], { windowsHide: true, encoding: 'utf8', timeout: 30000, env: { ...process.env,
    WEEDOUT_TEST_ROOT: root, WEEDOUT_TEST_UI: automation ? resolve(import.meta.dirname, 'window.ps1') : '',
  }}).trim();
}

async function launch(run, journey) {
  const profile = resolve(root, 'web-' + run);
  // Hosted WebView2 rendered Home without writing EBWebView/DevToolsActivePort.
  // Assign a loopback port on the disposable runner and wait for the endpoint.
  const hosted = process.env.GITHUB_ACTIONS === 'true' && process.env.RUNNER_ENVIRONMENT === 'github-hosted';
  let port = 0;
  if (hosted && !automation) {
    const listener = createServer().listen(0, '127.0.0.1');
    await once(listener, 'listening');
    port = listener.address().port;
    await new Promise(resolve => listener.close(resolve));
  }
  const app = spawn(exe, [], { env: {
    ...process.env, WEEDOUT_WINDOW_DIR: root, WEEDOUT_MODEL_DIR: root, WEEDOUT_LIBRARY_DIR: library,
    WEEDOUT_CUDA_DIR: resolve(root, 'cuda'), WEEDOUT_WEIGHTS: resolve(root, 'missing.onnx'),
    WEBVIEW2_USER_DATA_FOLDER: profile,
    WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `${automation ? '' : '--remote-debugging-port=' + port} --force-renderer-accessibility --disable-gpu --disable-background-networking --host-resolver-rules="MAP * ~NOTFOUND"`,
  }});
  let browser;
  try {
    await once(app, 'spawn');
    for (let i = 0; !automation && i < 300 && app.exitCode === null; i++) {
      await delay(100);
      if (!port) {
        port = Number((await readFile(resolve(profile, 'EBWebView/DevToolsActivePort'), 'utf8')
          .catch(() => '')).split('\n')[0]);
      }
      if (!port) continue;
      const endpoint = 'http://127.0.0.1:' + port;
      const ready = await fetch(endpoint + '/json/version', { signal: AbortSignal.timeout(1000) })
        .then(response => response.ok).catch(() => false);
      if (ready) {
        browser = await chromium.connectOverCDP(endpoint);
        break;
      }
    }
    const errors = [];
    let page;
    if (browser) {
      const context = browser.contexts()[0];
      page = context.pages()[0] ?? await context.waitForEvent('page');
      page.setDefaultTimeout(6000);
      page.on('pageerror', e => errors.push(e.message));
      await page.getByText('Remove a background').waitFor();
    } else {
      assert.ok(automation || (hosted && run === 1 && app.exitCode === null),
        `WebView2 unavailable on launch ${run}, port ${port}, app exit ${app.exitCode}`);
      automation = true;
      console.log('Windows UI Automation launch', run);
    }
    // MainWindowHandle can change to a helper window while the caption is minimized.
    const hwnd = Number(native(app.pid, 'if ($app.MainWindowTitle -ne "Weedout") { throw "Expected Weedout" }; $w'));
    const win = action => native(app.pid, action, hwnd);
    if (!page) win("$null = Wait-Control 'Remove a background'");
    const button = name => {
      if (page) return page.getByRole('banner').getByRole('button', { name, exact: true });
      return {
        click: () => win(`Invoke-Button '${name}'`),
        press: key => win(`Press-Button '${name}' '${key}'`),
        waitFor: () => win(`$null = Wait-Control '${name}' -Button`),
      };
    };
    await journey(page, button, win);
    for (let i = 0; i < 50 && app.exitCode === null; i++) await delay(100);
    assert.equal(app.exitCode, 0);
    assert.deepEqual(errors, []);
  } finally {
    try { await browser?.close(); } finally { app.kill(); }
  }
}

const frame = win => win('$r = New-Object int[] 4; if (![Test.Window]::GetWindowRect($w,$r)) { throw "No frame" }; $r -join ","');
const bounds = (page, win) => page ? page.evaluate(() => [screenX, screenY, outerWidth, outerHeight]) : frame(win);
let normal, displays;
await launch(1, async (page, button, win) => {
  displays = JSON.parse(win(`
    Add-Type -AssemblyName System.Windows.Forms
    ConvertTo-Json -InputObject @([Windows.Forms.Screen]::AllScreens |
      Sort-Object Primary -Descending | ForEach-Object { $_.WorkingArea })
  `));
  const { X, Y } = displays[0];
  assert.equal(win(`[Test.Window]::MoveWindow($w,${X + 32},${Y + 36},690,460,$true)`), 'True');
  await delay(200);
  normal = await bounds(page, win);
  await button('Maximize').press('Enter');
  await button('Restore').waitFor();
  assert.equal(win('[Test.Window]::IsZoomed($w)'), 'True');
  await button('Minimize').press('Enter');
  assert.equal(win('[Test.Window]::IsIconic($w)'), 'True');
  assert.equal(win('[Test.Window]::PostMessageW($w,16,[IntPtr]::Zero,[IntPtr]::Zero)'), 'True');
});
await launch(2, async (page, button, win) => {
  await button('Restore').waitFor();
  assert.equal(win('[Test.Window]::IsZoomed($w)'), 'True');
  await button('Restore').click();
  await button('Maximize').waitFor();
  assert.deepEqual(await bounds(page, win), normal);
  await button('Minimize').press('Enter');
  assert.equal(win('[Test.Window]::IsIconic($w)'), 'True');
  assert.equal(win('[Test.Window]::PostMessageW($w,16,[IntPtr]::Zero,[IntPtr]::Zero)'), 'True');
});
await launch(3, async (page, button, win) => {
  assert.equal(win('[Test.Window]::IsIconic($w)'), 'False');
  assert.deepEqual(await bounds(page, win), normal);
  // Target the drag region without global pointer input.
  const doublePress = () => page ? page.getByRole('banner').dispatchEvent('mousedown', { button: 0, detail: 2 })
    : win('Invoke-HeaderDoubleClick');
  await doublePress();
  await button('Restore').waitFor();
  await doublePress();
  await button('Maximize').waitFor();
  await button('Close').click();
});
const settings = resolve(root, 'window-v1.json');
for (const [run, data] of [[4, '{'], [5, JSON.stringify({
  monitor: 'removed', x: -90000, y: 70000, width: 90000, height: 400, maximized: false,
})], [6, JSON.stringify({
  monitor: 'removed', x: 1e200, y: -1e200, width: 700, height: 480, maximized: false,
})]]) {
  await writeFile(settings, data);
  await launch(run, async (page, button, win) => {
    await button('Maximize').waitFor();
    if (!page) {
      const [x, y, right, bottom] = frame(win).split(',').map(Number);
      assert.ok(displays.some(area => x >= area.X && y >= area.Y &&
        right <= area.X + area.Width + 1 && bottom <= area.Y + area.Height + 1));
    } else assert.ok(await page.evaluate(() =>
      screenX >= screen.availLeft && screenY >= screen.availTop &&
      screenX + outerWidth <= screen.availLeft + screen.availWidth + 1 &&
      screenY + outerHeight <= screen.availTop + screen.availHeight + 1));
    await button('Close').click();
  });
}
// Compare physical frames across repeated restarts on every attached display.
for (const [i, area] of displays.entries()) {
  let original;
  for (let restart = 0; restart < 3; restart++) {
    await launch(`display-${i}-${restart}`, async (page, button, win) => {
      if (!restart) {
        const x = area.X + 23, y = area.Y + 31;
        const move = `[Test.Window]::MoveWindow($w,${x},${y},${area.Width - 70},${area.Height - 80},$true)`;
        // Let the DPI transition settle before sizing the outer frame.
        win(move);
        win(move);
        original = frame(win);
        assert.equal(original, [x, y, area.X + area.Width - 47, area.Y + area.Height - 49].join(','));
      } else {
        if (restart === 2) {
          await button('Restore').click();
          await button('Maximize').waitFor();
        }
        assert.equal(frame(win), original);
      }
      if (!restart) {
        await button('Minimize').press('Enter');
        assert.equal(win('[Test.Window]::IsIconic($w)'), 'True');
        assert.equal(win('[Test.Window]::PostMessageW($w,16,[IntPtr]::Zero,[IntPtr]::Zero)'), 'True');
      } else {
        if (restart === 1) {
          await button('Maximize').press('Enter');
          await button('Restore').waitFor();
        }
        await button('Close').press('Space');
      }
    });
  }
}
// The frame can change while a guarded close waits for confirmation.
let confirmed;
await launch('confirm', async (page, button, win) => {
  if (!page) win('Open-Fixture');
  else {
    const png = await page.evaluate(() => document.createElement('canvas').toDataURL().split(',')[1]);
    await page.locator('input[type=file]').setInputFiles({
      name: 'private.png', mimeType: 'image/png', buffer: Buffer.from(png, 'base64'),
    });
    await page.getByText('Private · in memory only').waitFor();
  }
  await button('Close').click();
  const discard = page ? page.getByRole('button', { name: 'Discard', exact: true }) : button('Discard');
  await discard.waitFor();
  const { X, Y, Width, Height } = displays[0];
  const move = `[Test.Window]::MoveWindow($w,${X + 50},${Y + 50},${Width - 120},${Height - 120},$true)`;
  win(move);
  win(move);
  confirmed = frame(win);
  await discard.click();
});
await launch('confirmed', async (page, button, win) => {
  assert.equal(frame(win), confirmed);
  await button('Close').click();
});
console.log('Windows controls and isolated restarts passed');
