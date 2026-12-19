@echo off
setlocal
set "DRIVER=%~1"
if not defined DRIVER set "DRIVER=direct3d12"
set "MODE=%~2"
if not defined MODE set "MODE=--mesh"
set "LOG=%~dp0gpu-diagnostic.log"
"%~dp0GpuFoundation.exe" "%DRIVER%" "%MODE%" > "%LOG%" 2>&1
set "STATUS=%ERRORLEVEL%"
type "%LOG%"
exit /b %STATUS%
