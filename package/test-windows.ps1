# Exercise the installed hotkey path against an independent foreground editor.
# Only the recognizer is simulated. Never run this on a user's active desktop.
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') { throw 'Requires an isolated CI desktop' }
Add-Type -AssemblyName System.Windows.Forms
Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;
public class DesktopTest {
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);
}
'@
$env:HOME = Join-Path $env:RUNNER_TEMP 'nevisa-smoke'
$settings = Join-Path $env:HOME '.config/nevisa'
New-Item -ItemType Directory -Force $settings | Out-Null
Set-Content -NoNewline -Encoding ascii -Path "$settings/shortcut" -Value 'Ctrl+Shift+KeyK'
$env:NEVISA_UI_TEST = '1'
$app = Start-Process target/release/nevisa-desktop.exe -PassThru
$form = New-Object System.Windows.Forms.Form
$field = New-Object System.Windows.Forms.TextBox
$form.Controls.Add($field)
function Pump-Events([int]$count) {
    for ($i=0; $i -lt $count; $i++) {
        [System.Windows.Forms.Application]::DoEvents()
        Start-Sleep -Milliseconds 50
    }
}
try {
    Pump-Events 80
    if ($app.HasExited) { throw "Nevisa exited before test" }
    $form.Show()
    $form.Activate()
    [void][DesktopTest]::SetForegroundWindow($form.Handle)
    [void]$field.Focus()
    Pump-Events 20
    if ([DesktopTest]::GetForegroundWindow() -ne $form.Handle) { throw 'Editor not foreground' }
    try {
        foreach ($key in 0x11,0x10,0x4b) { [DesktopTest]::keybd_event($key,0,0,[UIntPtr]::Zero) }
        Pump-Events 32
        if ($field.Text.Length) { throw 'Pasted before release' }
    } finally {
        foreach ($key in 0x4b,0x10,0x11) { [DesktopTest]::keybd_event($key,0,2,[UIntPtr]::Zero) }
    }
    Pump-Events 70
    if ($field.Text -ne 'سلام دنیا امروز خوبه تمام') { throw 'No final Persian transcript in external editor' }
    Write-Host 'Verified external hotkey and paste with simulated speech'
} finally {
    $form.Dispose()
    if (!$app.HasExited) { Stop-Process -Id $app.Id }
}
