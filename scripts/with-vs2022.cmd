@echo off
rem Run a command with the Visual Studio 2022 Build Tools C++ environment.
rem Needed while a newer, incomplete Visual Studio (18) install is picked up first.
rem Usage:  scripts\with-vs2022.cmd npm run tauri dev
call "C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools\VC\Auxiliary\Build\vcvars64.bat" >nul || exit /b 1
%*
