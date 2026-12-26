@echo off
rem Drop your Deer Hunter II CD, disc image (.iso) or "Deer Hunter 2.exe" on this file, or double-click it.
title Installing Deer Hunter II
echo Installing Deer Hunter II. This takes about a minute...
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0files\install.ps1" -Source "%~1"
