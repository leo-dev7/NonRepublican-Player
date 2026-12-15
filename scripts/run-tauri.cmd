@echo off
setlocal
set "PATH=%USERPROFILE%\.cargo\bin;%USERPROFILE%\scoop\apps\mingw\current\bin;C:\nvm4w\nodejs;%PATH%"
set "CARGO_TARGET_DIR=C:\Users\leo\Documents\Projeto\target"

set "NODE_EXE=C:\nvm4w\nodejs\node.exe"
if not exist "%NODE_EXE%" (
  set "NODE_EXE=node"
)

"%NODE_EXE%" "%~dp0run-tauri.cjs" %*
