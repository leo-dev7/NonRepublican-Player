$DesktopPath = [Environment]::GetFolderPath('Desktop')
$ShortcutPath = Join-Path $DesktopPath "Nada Republicano Player.lnk"
$ProjectDir = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path

$Candidates = @(
    "C:\Users\leo\Documents\Projeto\target\x86_64-pc-windows-gnu\release\nada-republicano-player.exe",
    "C:\Users\leo\Documents\Projeto\target\x86_64-pc-windows-gnu\debug\nada-republicano-player.exe",
    (Join-Path $ProjectDir "src-tauri\target\release\nada-republicano-player.exe"),
    (Join-Path $ProjectDir "src-tauri\target\debug\nada-republicano-player.exe")
)

$TauriExe = $null
foreach ($c in $Candidates) {
    if (Test-Path $c) {
        $TauriExe = $c
        break
    }
}

$WshShell = New-Object -ComObject WScript.Shell
$Shortcut = $WshShell.CreateShortcut($ShortcutPath)
if ($TauriExe) {
    $Shortcut.TargetPath = $TauriExe
    $Shortcut.Arguments = ""
    $Shortcut.WorkingDirectory = Split-Path $TauriExe
    $Shortcut.IconLocation = "$TauriExe,0"
} else {
    $Shortcut.TargetPath = "powershell.exe"
    $Shortcut.Arguments = "-NoExit -Command Set-Location '$ProjectDir'; npm run dev"
    $Shortcut.WorkingDirectory = $ProjectDir
}
$Shortcut.Description = "Nada Republicano Player - LMS Local & MPC Companion (Tauri v2)"
$Shortcut.Save()

Write-Host "Atalho atualizado com sucesso na Area de Trabalho: $ShortcutPath"
