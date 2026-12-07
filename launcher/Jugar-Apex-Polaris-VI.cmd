@echo off
title Apex Polaris VI (RX 580 Edition)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0Launch-Apex-Polaris-VI.ps1"
if errorlevel 1 pause
