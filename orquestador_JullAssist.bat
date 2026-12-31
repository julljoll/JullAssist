@echo off
@REM ==============================================================================
@REM JULLASSIST v2.0.0 — ORQUESTADOR MAESTRO WINDOWS (PODMAN ROOTLESS + RUST)
@REM Stack 100% IBM: Granite 3.3 8B + Embedding R2 + Guardian 6D + Carbon UI
@REM ==============================================================================
chcp 65001 >nul 2>nul
cd /d "%~dp0"
title JullAssist v2.0.0 - Asistente Juridico RAG 100% IBM (Podman Rootless + Rust)

set "HF_HUB_DISABLE_TELEMETRY=1"
set "HF_HUB_DISABLE_XET_STORAGE=1"
set "DO_NOT_TRACK=1"
set "ANONYMIZED_TELEMETRY=False"

echo =========================================================================================
echo  ⚖️  JULLASSIST v2.0.0 — ASISTENTE JURIDICO RAG 100%% IBM EN RUST (HARVEY + ALEXA)
echo  🎨  Sistema de Diseno: IBM Carbon Design System v11 (carbon-mcp)
echo  🦭  Perfil Windows 10/11 — Podman Rootless (Loopback seguro 127.0.0.1:8090)
echo =========================================================================================
echo.
echo  [1] Levantar JullAssist en Podman Rootless (podman compose up -d --build)
echo  [2] Aprovisionar Modelos 100%% IBM Granite en Podman (Ollama Vault)
echo  [3] Ejecutar Suite QA Rust en Podman (--target tester, sin Visual Studio C++)
echo  [4] Sincronizar y sellar Corpus RAG/ de JullBrain (jullassist sync)
echo  [5] Compilar e iniciar en Windows Nativo (cargo run --release -- serve)
echo  [6] Detener Enclave Podman Rootless (podman compose down)
echo  [0] Salir
echo.
set /p "OPT=Seleccione una opcion [0-6]: "

if "%OPT%"=="1" (
    call :ENSURE_PODMAN || exit /b 1
    podman compose -f podman-compose.yml up -d --build
    echo [OK] Portal IBM Carbon activo en http://127.0.0.1:8090
    pause
    exit /b 0
)
if "%OPT%"=="2" (
    call :ENSURE_PODMAN || exit /b 1
    podman exec jullassist-ollama ollama pull granite3.3:8b
    podman exec jullassist-ollama ollama pull granite3.2-guardian:5b
    podman exec jullassist-ollama ollama pull granite-embedding:278m
    pause
    exit /b 0
)
if "%OPT%"=="3" (
    call :ENSURE_PODMAN || exit /b 1
    podman build --target tester -f Containerfile -t localhost/jullassist-tester:2.0.0 .
    echo [OK] Suite QA Rust aprobada dentro de Podman.
    pause
    exit /b 0
)
if "%OPT%"=="4" (
    call :ENSURE_PODMAN || exit /b 1
    podman exec jullassist-core /usr/local/bin/jullassist sync
    pause
    exit /b 0
)
if "%OPT%"=="5" (
    cargo run --release --bin jullassist -- serve --host 127.0.0.1 --port 8090
    pause
    exit /b 0
)
if "%OPT%"=="6" (
    call :ENSURE_PODMAN || exit /b 1
    podman compose -f podman-compose.yml down
    echo [OK] Enclave Podman detenido.
    pause
    exit /b 0
)
exit /b 0

:ENSURE_PODMAN
where podman >nul 2>nul
if errorlevel 1 (
    echo [ERROR] Podman no esta instalado en Windows.
    echo         Instalalo con: winget install RedHat.Podman
    pause
    exit /b 1
)
podman info >nul 2>nul
if errorlevel 1 (
    echo [PODMAN] Iniciando maquina virtual WSL2 de Podman...
    podman machine start
    if errorlevel 1 (
        echo [ERROR] No se pudo iniciar Podman Machine. Ejecuta: podman machine init ^&^& podman machine start
        pause
        exit /b 1
    )
)
if not exist ".\logs" mkdir ".\logs"
if exist "..\JullBrain\RAG" (
    set "JULLBRAIN_RAG_HOST_PATH=../JullBrain/RAG"
    if not exist "..\JullBrain\RAG\modelos_ia\ollama" mkdir "..\JullBrain\RAG\modelos_ia\ollama"
) else (
    set "JULLBRAIN_RAG_HOST_PATH=./RAG"
    if not exist ".\RAG\datos_brutos" mkdir ".\RAG\datos_brutos"
    if not exist ".\RAG\Informacion_docling_rag" mkdir ".\RAG\Informacion_docling_rag"
    if not exist ".\RAG\normativas_chunks" mkdir ".\RAG\normativas_chunks"
    if not exist ".\RAG\modelos_ia\ollama" mkdir ".\RAG\modelos_ia\ollama"
    if not exist ".\RAG\notebooks_db" mkdir ".\RAG\notebooks_db"
)
echo [OK] Podman activo. Corpus RAG: %JULLBRAIN_RAG_HOST_PATH%
exit /b 0
