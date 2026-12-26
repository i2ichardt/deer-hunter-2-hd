@echo off
rem Drop your Deer Hunter II CD, disc image (.iso, .bin, .cue), "Deer Hunter 2.exe" or game folder on this file, or double-click it.
title Installing Deer Hunter II HD
if not exist "%~dp0files\install.ps1" (
  echo Please unzip the whole download first: right-click it and choose "Extract All...".
  echo Then start "Install Deer Hunter II HD" from the new folder.
  pause
  exit /b 1
)
echo Installing Deer Hunter II HD. This takes a minute or two...
rem Not as an argument: the last \ of a drive like D:\ would swallow the quote after it.
set "DH2_SOURCE=%~1"
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0files\install.ps1"
