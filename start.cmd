@echo off
setlocal
cd /d "%~dp0"

set "PATH=%USERPROFILE%\.cargo\bin;%USERPROFILE%\scoop\apps\mingw\current\bin;C:\nvm4w\nodejs;%PATH%"
set "RELEASE_EXE=C:\Users\leo\Documents\Projeto\target\x86_64-pc-windows-gnu\release\nada-republicano-player.exe"

echo [1/2] Iniciando interface (Vite)...
start "Vite-LMS" /min cmd /c "npm run dev:fe"

:: Aguarda 1 segundo para o Vite estar pronto
timeout /t 1 /nobreak >nul

echo [2/2] Abrindo Nada Republicano Player...
start "" "%RELEASE_EXE%"
