@echo off
rem Toss Front 1.5 - LineageOS 23.2 installer launcher (Windows)
rem Builds with Rust on the first run (later runs rebuild only what changed).
chcp 65001 >nul
cd /d "%~dp0"
where cargo >nul 2>nul
if %errorlevel%==0 (
  cargo run --release --quiet --bin 1p5-lineageos -- %*
) else if exist "target\release\1p5-lineageos.exe" (
  "target\release\1p5-lineageos.exe" %*
) else (
  echo Rust ^(cargo^) is required. Install it from https://rustup.rs and run this again.
  echo Rust ^(cargo^) is required. Install it from https://rustup.rs and run this again.
  pause
  exit /b 1
)
if errorlevel 1 pause
