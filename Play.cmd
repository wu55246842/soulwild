@echo off
cd /d "%~dp0"
if not exist "target\release\soulwild.exe" (
    cargo build --release --locked
    if errorlevel 1 (
        pause
        exit /b 1
    )
)
echo Open http://127.0.0.1:4387/ after the game starts.
"target\release\soulwild.exe"
if errorlevel 1 pause
