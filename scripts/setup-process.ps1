param(
    [Parameter(Mandatory)][ValidateSet('Cancel','Install','Repair','Conflict','RejectRemoval','Remove')][string]$Action,
    [Parameter(Mandatory)][string]$Setup
)
$ErrorActionPreference = 'Stop'

if ($Action -in 'RejectRemoval','Remove') {
    # NSIS normally relaunches from TEMP to delete itself. Wait for that tree
    # on removal. For rejection, stay in place so we get the actual exit code.
    $arguments = '/S'
    $expected = 0
    if ($Action -eq 'RejectRemoval') {
        $arguments += " _?=$(Split-Path -LiteralPath $Setup)"
        $expected = 2
    }
    Write-Host "Running registered uninstaller ($Action)"
    $uninstaller = Start-Process -FilePath $Setup -ArgumentList $arguments -Wait -PassThru
    if ($uninstaller.ExitCode -ne $expected) {
        throw "Uninstaller $Action exited with $($uninstaller.ExitCode), expected $expected"
    }
    return
}

# Windows PowerShell UI Automation can expose native message-box buttons as
# panes without InvokePattern. Address only controls on this Setup's dialogs.
Add-Type @"
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
using System.Text;

public static class SetupDialog {
    delegate bool Callback(IntPtr window, IntPtr data);
    [DllImport("user32")] static extern bool EnumWindows(Callback callback, IntPtr data);
    [DllImport("user32")] static extern uint GetWindowThreadProcessId(IntPtr window, out int pid);
    [DllImport("user32")] static extern bool IsWindowVisible(IntPtr window);
    [DllImport("user32")] static extern bool IsWindowEnabled(IntPtr window);
    [DllImport("user32")] static extern IntPtr GetDlgItem(IntPtr window, int id);
    [DllImport("user32", CharSet=CharSet.Unicode)]
    static extern int GetClassName(IntPtr window, StringBuilder name, int length);
    [DllImport("user32", CharSet=CharSet.Unicode)]
    static extern IntPtr SendMessageTimeout(IntPtr window, int msg, IntPtr size,
        StringBuilder text, int flags, int timeout, out IntPtr result);
    [DllImport("user32", SetLastError=true)]
    static extern bool PostMessage(IntPtr window, int msg, IntPtr w, IntPtr l);

    static bool Matches(IntPtr window, int pid, string type) {
        int owner;
        GetWindowThreadProcessId(window, out owner);
        if (owner != pid || !IsWindowVisible(window) || !IsWindowEnabled(window)) return false;
        var name = new StringBuilder(64);
        GetClassName(window, name, name.Capacity);
        return name.ToString() == type;
    }

    public static List<IntPtr> Windows(int pid) {
        var dialogs = new List<IntPtr>();
        EnumWindows(delegate(IntPtr window, IntPtr data) {
            if (Matches(window, pid, "#32770")) dialogs.Add(window);
            return true;
        }, IntPtr.Zero);
        return dialogs;
    }

    public static string Text(IntPtr window, int id) {
        var item = GetDlgItem(window, id);
        if (item == IntPtr.Zero) return "";
        var text = new StringBuilder(512);
        IntPtr result;
        // WM_GETTEXT with SMTO_ABORTIFHUNG
        SendMessageTimeout(item, 13, (IntPtr)text.Capacity, text, 2, 500, out result);
        return text.ToString();
    }

    public static bool Click(IntPtr window, int pid, int id) {
        var button = GetDlgItem(window, id);
        if (!Matches(button, pid, "Button")) return false;
        if (!PostMessage(button, 0xF5, IntPtr.Zero, IntPtr.Zero)) // BM_CLICK
            throw new System.ComponentModel.Win32Exception(Marshal.GetLastWin32Error());
        return true;
    }
}
"@

$process = Start-Process -FilePath $Setup -PassThru
$deadline = [DateTime]::UtcNow.AddSeconds(60)
$phase = 'confirmation'
$last = 'no enabled dialog'
try {
    while (!$process.WaitForExit(150)) {
        if ([DateTime]::UtcNow -gt $deadline) { throw 'Setup timed out' }
        foreach ($window in [SetupDialog]::Windows($process.Id)) {
            $message = [SetupDialog]::Text($window, 65535)
            $primary = [SetupDialog]::Text($window, 1)
            $secondary = [SetupDialog]::Text($window, 2)
            $last = "dialog=$window message='$message' ID1='$primary' ID2='$secondary'"
            if ($phase -eq 'confirmation' -and $message -like '*Install or replace Weedout*') {
                $id = if ($Action -eq 'Cancel') { 2 } else { 1 }
                $next = if ($Action -eq 'Cancel') { 'exit' } elseif ($Action -eq 'Conflict') { 'conflict' } else { 'completion' }
            } elseif ($phase -eq 'conflict' -and $message -like '*Cannot confirm ownership*') {
                # Windows can give the sole OK button IDCANCEL (2).
                $id = if ($secondary -eq 'OK') { 2 } else { 1 }
                $next = 'exit'
            } elseif ($phase -eq 'completion' -and $primary.TrimStart('&') -eq 'Close') {
                $id = 1
                $next = 'exit'
            } elseif ($message -and $message -notlike '*Install or replace Weedout*' -and $phase -ne 'exit') {
                throw 'Unexpected Setup prompt'
            } else { continue }
            if ([SetupDialog]::Click($window, $process.Id, $id)) {
                Write-Host "Setup $Action $phase clicked ID $id"
                $phase = $next
                break
            }
        }
    }
    $expected = if ($Action -in 'Conflict','Cancel') { 2 } else { 0 }
    if ($phase -ne 'exit' -or $process.ExitCode -ne $expected) {
        throw "Setup exited with $($process.ExitCode), expected $expected"
    }
} catch {
    throw "Setup $Action PID $($process.Id) waiting for $phase ($last): $_"
} finally {
    if (!$process.HasExited) { $process.Kill(); $process.WaitForExit() }
    $process.Dispose()
}
