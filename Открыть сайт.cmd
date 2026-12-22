@echo off
rem Builds the course site and opens it in the default browser.
rem Keep this window open while reading. Close it (or press Ctrl+C) to stop the site.
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0tools\build-site.ps1" -Serve -Open
