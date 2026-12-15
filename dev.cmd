@echo off
setlocal
set "PATH=%USERPROFILE%\.cargo\bin;%USERPROFILE%\scoop\apps\mingw\current\bin;C:\nvm4w\nodejs;%PATH%"
set "CARGO_TARGET_DIR=C:\Users\leo\Documents\Projeto\target"
echo ========================================================
echo  Iniciando Nada Republicano Player (Tauri v2 Dev Mode)
echo ========================================================
call "%~dp0scripts\run-tauri.cmd" dev

