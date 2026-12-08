@echo off
setlocal
chcp 65001 >nul
title SUBLIX - Luon chay ban moi nhat (Dev Mode)

rem ============================================================
rem  SUBLIX - FILE CHAY CHUAN (moi lan chay = code moi nhat)
rem  Khong can build release nua.
rem  - Sua giao dien (React): tu cap nhat ngay (hot reload)
rem  - Sua code Rust: tu build lai, cho 10-60 giay
rem  - Cua so console nay la log cua app; dong no = tat app
rem  - Muon ban dong goi sieu toc: src-tauri\target\release\sublix.exe
rem ============================================================

rem 0) Thu muc du an.
rem    - Mac dinh: duong dan cua may dang dung (sua o day khi chuyen may).
rem    - Neu duong dan mac dinh khong ton tai -> dung thu muc chua file .bat nay
rem      => file nay chay duoc tren MOI MAY ma khong can sua lai.
set "PROJECT_DIR=C:\AI Project\Sublix"
if not exist "%PROJECT_DIR%\package.json" set "PROJECT_DIR=%~dp0"
if exist "%PROJECT_DIR%\" set "PROJECT_DIR=%PROJECT_DIR:~0,-1%"

rem 1) Tat Sublix dang chay (neu co) de tranh khoa file
taskkill /F /IM sublix.exe /T >nul 2>&1
rem 1b) Don tien trinh mo coi cua lan chay truoc: Vite giu cong 1420/1421 (strictPort
rem     => "Port 1420 is already in use", app khong mo duoc) va WebView2 giu cong CDP 9223.
powershell -NoProfile -ExecutionPolicy Bypass -Command "Get-NetTCPConnection -LocalPort 1420,1421,9223 -State Listen -ErrorAction SilentlyContinue | ForEach-Object { Get-Process -Id $_.OwningProcess -ErrorAction SilentlyContinue } | Where-Object { $_.ProcessName -in 'node','msedgewebview2' } | Stop-Process -Force -ErrorAction SilentlyContinue" >nul 2>&1

rem 2) Vao thu muc du an
if not exist "%PROJECT_DIR%\package.json" (
  echo [LOI] Khong tim thay du an Sublix tai: %PROJECT_DIR%
  echo       Sua lai dong "set PROJECT_DIR=..." trong file nay.
  pause
  exit /b 1
)
cd /d "%PROJECT_DIR%"

rem 3) Dam bao cargo/rustc co trong PATH cua phien nay
set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"

rem 3b) Build Rust ra thu muc trong workspace (mac dinh cua Cargo)
rem     Neu CARGO_TARGET_DIR da duoc dat s truoc (vd: tach build rieng cho fork
rem     de khong dung chung target voi ban goc) -> giu nguyen gia tri do.
if not defined CARGO_TARGET_DIR set "CARGO_TARGET_DIR=%PROJECT_DIR%\src-tauri\target"

rem 4) Cai dependencies neu thieu (may moi / node_modules bi xoa)
if not exist "node_modules" (
  echo [Setup] Chua co node_modules, dang cai dat dependencies...
  call npm install
)

echo ============================================================
echo   SUBLIX - dang mo ban MOI NHAT...
echo   Lan dau / sau khi sua code Rust se cho 10-60 giay de build.
echo   Dong cua so nay = tat app.
echo ============================================================
echo.

rem 5) Chay che do dev: luon dong bo voi code hien tai trong may
rem    FORK: port 9223 (KHAC 9222 cua ban goc) + "FORC" trong title de phan biet
set "WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS=--remote-debugging-port=9223"
title SUBLIX FORK - Safe Copy (Dev Mode) - port 9223
call npm run tauri dev

echo.
echo [Sublix da tat - co the dong cua so nay]
pause
