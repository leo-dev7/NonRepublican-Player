use std::process::Command;
use tauri::AppHandle;

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x08000000;

pub fn execute_snap_assist(_app: &AppHandle, ratio: f64) {
    let r = if ratio <= 0.0 || ratio >= 1.0 { 0.4 } else { ratio };

    // Run powershell to dock MPC on right half of primary display
    let ps = format!(
        r#"
Add-Type -AssemblyName System.Windows.Forms
$screen = [System.Windows.Forms.Screen]::PrimaryScreen.WorkingArea
$appWidth = [int]($screen.Width * {r})
$mpcWidth = $screen.Width - $appWidth
$mpcX = $screen.X + $appWidth
$mpcY = $screen.Y
$mpcHeight = $screen.Height

for ($i = 0; $i -lt 15; $i++) {{
  $procs = Get-Process -Name "mpc-hc64","mpc-be64","mpc-hc","mpc-be" -ErrorAction SilentlyContinue | Where-Object {{ $_.MainWindowHandle -ne [IntPtr]::Zero }}
  if ($procs) {{ break }}
  Start-Sleep -Milliseconds 150
}}

if ($procs) {{
  $code = @'
    using System;
    using System.Runtime.InteropServices;
    public class WinSnapHelper {{
      [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr hWnd, int X, int Y, int nWidth, int nHeight, bool bRepaint);
      [DllImport("user32.dll")] public static extern bool ShowWindowAsync(IntPtr hWnd, int nCmdShow);
      [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
    }}
'@
  Add-Type -TypeDefinition $code -Language CSharp -ErrorAction SilentlyContinue
  foreach ($p in $procs) {{
    try {{
      [WinSnapHelper]::ShowWindowAsync($p.MainWindowHandle, 9)
      [WinSnapHelper]::MoveWindow($p.MainWindowHandle, $mpcX, $mpcY, $mpcWidth, $mpcHeight, $true)
    }} catch {{}}
  }}
}}
"#
    );

    let mut cmd = Command::new("powershell.exe");
    cmd.args(["-NoProfile", "-NonInteractive", "-Command", &ps]);

    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);

    let _ = cmd.spawn();
}

