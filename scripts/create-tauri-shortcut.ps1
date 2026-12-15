$DesktopPath = [Environment]::GetFolderPath('Desktop')
$ShortcutPath = Join-Path $DesktopPath "(TAURI)Nada Republicano Player.lnk"
$ProjectDir = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$ReleaseExe = "C:\Users\leo\Documents\Projeto\target\x86_64-pc-windows-gnu\release\nada-republicano-player.exe"
$IcoPath = Join-Path $ProjectDir "resources\icon.ico"

$WshShell = New-Object -ComObject WScript.Shell
$Shortcut = $WshShell.CreateShortcut($ShortcutPath)
$Shortcut.TargetPath = $ReleaseExe
$Shortcut.Arguments = ""
$Shortcut.WorkingDirectory = $ProjectDir
if (Test-Path $IcoPath) {
    $Shortcut.IconLocation = "$IcoPath,0"
}
$Shortcut.Description = "Nada Republicano Player - LMS Local & MPC Companion (Tauri v2)"
$Shortcut.Save()

Write-Host "Atalho nativo atualizado com sucesso na Area de Trabalho: $ShortcutPath"
