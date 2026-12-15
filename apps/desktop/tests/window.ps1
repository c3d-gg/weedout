using namespace System.Windows.Automation
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$window = [AutomationElement]::FromHandle($w)

function Wait-Control($name, [switch]$Button) {
    $condition = [PropertyCondition]::new([AutomationElement]::NameProperty, $name)
    if ($Button) {
        $condition = [AndCondition]::new($condition, [PropertyCondition]::new(
            [AutomationElement]::ControlTypeProperty, [ControlType]::Button))
    }
    $deadline = [datetime]::UtcNow.AddSeconds(15)
    do {
        $control = $window.FindFirst([TreeScope]::Descendants, $condition)
        if ($control -and $control.Current.IsEnabled) { return $control }
        Start-Sleep -Milliseconds 100
    } while ([datetime]::UtcNow -lt $deadline)
    throw "Missing control: $name"
}

function Invoke-Button($name) {
    (Wait-Control $name -Button).GetCurrentPattern([InvokePattern]::Pattern).Invoke()
    Start-Sleep -Milliseconds 500
}

function Open-Fixture {
    Add-Type -AssemblyName System.Drawing
    $path = Join-Path $env:WEEDOUT_TEST_ROOT 'private.png'
    $image = [Drawing.Bitmap]::new(300,150)
    try { $image.Save($path, [Drawing.Imaging.ImageFormat]::Png) } finally { $image.Dispose() }
    Invoke-Button 'Select image'
    $deadline = [datetime]::UtcNow.AddSeconds(10)
    do {
        Start-Sleep -Milliseconds 100
        $dialog = $window.FindFirst([TreeScope]::Children,
            [PropertyCondition]::new([AutomationElement]::ClassNameProperty, '#32770'))
        if ($dialog) {
            $edit = $dialog.FindFirst([TreeScope]::Descendants, [AndCondition]::new(
                [PropertyCondition]::new([AutomationElement]::AutomationIdProperty, '1148'),
                [PropertyCondition]::new([AutomationElement]::ClassNameProperty, 'Edit')))
            $open = $dialog.FindFirst([TreeScope]::Descendants, [AndCondition]::new(
                [PropertyCondition]::new([AutomationElement]::AutomationIdProperty, '1'),
                [PropertyCondition]::new([AutomationElement]::ClassNameProperty, 'Button')))
            if ($edit -and $open) {
                Add-Type -Name Picker -Namespace Test -MemberDefinition '
                    [System.Runtime.InteropServices.DllImport("user32.dll", CharSet=System.Runtime.InteropServices.CharSet.Unicode)]
                    public static extern IntPtr SendMessageW(IntPtr w,int msg,IntPtr wp,string text);
                '
                # The common dialog can expose generic panes without Value or Invoke patterns.
                # Send WM_SETTEXT and WM_COMMAND only to this window's file picker.
                $handle = [IntPtr]$edit.Current.NativeWindowHandle
                if (!$handle.ToInt64() -or !$open.Current.NativeWindowHandle -or !$dialog.Current.NativeWindowHandle) {
                    throw 'Missing file picker handles'
                }
                if (![Test.Picker]::SendMessageW($handle,12,[IntPtr]::Zero,$path).ToInt64()) { throw 'Could not set file name' }
                Start-Sleep -Milliseconds 500
                if (![Test.Window]::PostMessageW([IntPtr]$dialog.Current.NativeWindowHandle,273,[IntPtr]1,[IntPtr]$open.Current.NativeWindowHandle)) { throw "Open failed" }
                $null = Wait-Control ('Private ' + [char]183 + ' in memory only')
                return
            }
        }
    } while ([datetime]::UtcNow -lt $deadline)
    throw 'Missing file picker'
}

function Get-Renderer {
    Add-Type -Name Renderer -Namespace Test -MemberDefinition '
        delegate bool EnumProc(IntPtr w, IntPtr data);
        [System.Runtime.InteropServices.DllImport("user32.dll")] static extern bool EnumChildWindows(IntPtr parent, EnumProc proc, IntPtr data);
        [System.Runtime.InteropServices.DllImport("user32.dll")] static extern int GetClassName(IntPtr w, System.Text.StringBuilder name, int length);
        public static IntPtr View(IntPtr parent) {
            IntPtr view = IntPtr.Zero;
            EnumChildWindows(parent, delegate(IntPtr w, IntPtr data) {
                var name = new System.Text.StringBuilder(256);
                GetClassName(w, name, 256);
                if (name.ToString() == "Chrome_RenderWidgetHostHWND") view = w;
                return true;
            }, IntPtr.Zero);
            return view;
        }
    '
    $view = [Test.Renderer]::View($w)
    if (!$view.ToInt64()) { throw 'Missing WebView renderer' }
    return $view
}

function Invoke-HeaderDoubleClick {
    $view = Get-Renderer
    foreach ($msg in 0x201,0x202,0x203,0x202) {
        if (![Test.Window]::PostMessageW($view,$msg,[IntPtr][int]($msg -ne 0x202),[IntPtr](20 * 65536 + 175))) {
            throw 'Header input failed'
        }
    }
}

function Press-Button($name, [ValidateSet('Enter','Space')]$key) {
    $view = Get-Renderer
    $button = Wait-Control $name -Button
    $button.SetFocus()
    $deadline = [datetime]::UtcNow.AddSeconds(5)
    while (!$button.Current.HasKeyboardFocus) {
        if ([datetime]::UtcNow -ge $deadline) { throw "Could not focus $name" }
        Start-Sleep -Milliseconds 50
    }
    # Include the scan code and previous-state/transition bits on WM_KEYUP.
    $code, $scan = if ($key -eq 'Enter') { 13, 28 } else { 32, 57 }
    $bits = ($scan -shl 16) -bor 1
    Start-Sleep -Milliseconds 100
    if (![Test.Window]::PostMessageW($view,0x100,[IntPtr]$code,[IntPtr]$bits)) { throw 'Key down failed' }
    Start-Sleep -Milliseconds 100
    if (![Test.Window]::PostMessageW($view,0x101,[IntPtr]$code,[IntPtr]($bits -bor 0xc0000000))) { throw 'Key up failed' }
    Start-Sleep -Milliseconds 500
}
