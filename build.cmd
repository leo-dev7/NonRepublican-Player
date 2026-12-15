@echo off
setlocal
set "PATH=%USERPROFILE%\.cargo\bin;%USERPROFILE%\scoop\apps\mingw\current\bin;C:\nvm4w\nodejs;%PATH%"
set "CARGO_TARGET_DIR=C:\Users\leo\Documents\Projeto\target"

echo ========================================================
echo  Compilando Nada Republicano Player (Frontend + Release)
echo ========================================================
call npm run build:fe
if %ERRORLEVEL% neq 0 (
    echo [ERRO] Falha no build do Frontend.
    exit /b %ERRORLEVEL%
)

cd src-tauri
cargo build --release
if %ERRORLEVEL% neq 0 (
    echo [ERRO] Falha na compilacao Rust.
    exit /b %ERRORLEVEL%
)
cd ..

powershell -ExecutionPolicy Bypass -File scripts\create-desktop-shortcut.ps1
echo [OK] Compilacao concluida com sucesso!

