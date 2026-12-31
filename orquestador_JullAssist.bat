@echo off
setlocal EnableExtensions EnableDelayedExpansion
@REM ==============================================================================
@REM JULLASSIST v2.0.0 — ORQUESTADOR INTELIGENTE WINDOWS (AUTO-SCAN & AUTO-INSTALL)
@REM Escanea el equipo, instala/configura dependencias faltantes y lanza JullAssist
@REM ==============================================================================
chcp 65001 >nul 2>nul
cd /d "%~dp0"
title JullAssist v2.0.0 - Auto-Scan e Inicio Asistente Juridico 100% IBM (Windows)

set "HF_HUB_DISABLE_TELEMETRY=1"
set "HF_HUB_DISABLE_XET_STORAGE=1"
set "DO_NOT_TRACK=1"
set "ANONYMIZED_TELEMETRY=False"

if exist "%USERPROFILE%\.cargo\bin" set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
if exist "%LOCALAPPDATA%\Programs\Ollama" set "PATH=%LOCALAPPDATA%\Programs\Ollama;%PATH%"
if exist "%ProgramFiles%\RedHat\Podman" set "PATH=%ProgramFiles%\RedHat\Podman;%PATH%"

call :SCAN_AND_AUTOCONFIG
if errorlevel 1 (
    echo.
    echo [AVISO] Algunos componentes requieren reiniciar la terminal o completar instalacion.
    pause
)

if /I "%~1"=="--scan-only" exit /b 0
if /I "%~1"=="--local" goto RUN_LOCAL
if /I "%~1"=="--up" goto RUN_PODMAN_UP

:MENU
echo.
echo =========================================================================================
echo  ⚖️  JULLASSIST v2.0.0 — ASISTENTE JURIDICO HARVEY 100%% IBM (RUST + LOCAL / PODMAN)
echo  🖥️  Equipo Escaneado: %CPU_CORES% nucleos CPU ^| RAM: %RAM_GB% GB ^| Corpus: %JULLBRAIN_RAG_HOST_PATH%
echo =========================================================================================
echo.
echo  [1] Iniciar JullAssist 100%% Local en Windows (Rust Nativo + Ollama Local 127.0.0.1:8090)
echo  [2] Levantar JullAssist en Podman Rootless (podman compose up -d --build)
echo  [3] Aprovisionar Modelos 100%% IBM Granite (Local y/o Podman)
echo  [4] Ejecutar Suite QA Forense en Rust (cargo test / Podman tester)
echo  [5] Sincronizar y Sellar Corpus RAG/ de JullBrain (SHA-256)
echo  [6] Re-escanear y Reparar Dependencias del Equipo
echo  [7] Detener Contenedores Podman Rootless
echo  [0] Salir
echo.
set /p "OPT=Seleccione una opcion [0-7]: "

if "%OPT%"=="1" goto RUN_LOCAL
if "%OPT%"=="2" goto RUN_PODMAN_UP
if "%OPT%"=="3" goto RUN_MODELS
if "%OPT%"=="4" goto RUN_TESTS
if "%OPT%"=="5" goto RUN_SYNC
if "%OPT%"=="6" (
    call :SCAN_AND_AUTOCONFIG
    pause
    goto MENU
)
if "%OPT%"=="7" (
    call :ENSURE_PODMAN_READY && podman compose -f podman-compose.yml down
    pause
    exit /b 0
)
exit /b 0

:RUN_LOCAL
call :ENSURE_OLLAMA_SERVICE
call :LOAD_MSVC_ENV
if "%HAS_CARGO_CACHE%"=="1" (
    cargo run --release --offline --bin jullassist -- serve --host 127.0.0.1 --port 8090
) else (
    cargo run --release --bin jullassist -- serve --host 127.0.0.1 --port 8090
)
pause
exit /b 0

:RUN_PODMAN_UP
call :ENSURE_PODMAN_READY || (pause & exit /b 1)
podman compose -f podman-compose.yml up -d --build
echo [OK] Portal Juridico activo en http://127.0.0.1:8090
pause
exit /b 0

:RUN_MODELS
where ollama >nul 2>nul
if not errorlevel 1 (
    call :ENSURE_OLLAMA_SERVICE
    echo [MODELOS] Verificando y descargando modelos 100%% IBM Granite en Ollama local...
    ollama pull granite3.3:8b
    ollama pull granite3.2-guardian:5b
    ollama pull granite-embedding:278m
) else (
    call :ENSURE_PODMAN_READY || (pause & exit /b 1)
    podman exec jullassist-ollama ollama pull granite3.3:8b
    podman exec jullassist-ollama ollama pull granite3.2-guardian:5b
    podman exec jullassist-ollama ollama pull granite-embedding:278m
)
pause
exit /b 0

:RUN_TESTS
call :LOAD_MSVC_ENV
where link.exe >nul 2>nul
if not errorlevel 1 (
    if "%HAS_CARGO_CACHE%"=="1" (
        cargo test --workspace --offline
    ) else (
        cargo test --workspace
    )
) else (
    call :ENSURE_PODMAN_READY || (pause & exit /b 1)
    podman build --target tester -f Containerfile -t localhost/jullassist-tester:2.0.0 .
)
pause
exit /b 0

:RUN_SYNC
call :LOAD_MSVC_ENV
where link.exe >nul 2>nul
if not errorlevel 1 (
    if "%HAS_CARGO_CACHE%"=="1" (
        cargo run --release --offline --bin jullassist -- sync
    ) else (
        cargo run --release --bin jullassist -- sync
    )
) else (
    call :ENSURE_PODMAN_READY || (pause & exit /b 1)
    podman exec jullassist-core /usr/local/bin/jullassist sync
)
pause
exit /b 0

@REM ==============================================================================
@REM ESCANEO INTEGRAL DEL EQUIPO E INSTALACION / CONFIGURACION AUTOMATICA
@REM ==============================================================================
:SCAN_AND_AUTOCONFIG
echo =========================================================================================
echo  🔍 [1/6] ESCANEANDO HARDWARE Y ENTORNO LOCAL EN WINDOWS...
echo =========================================================================================
set "CPU_CORES=%NUMBER_OF_PROCESSORS%"
set "RAM_GB=N/D"
for /f "usebackq tokens=*" %%R in (`powershell -NoProfile -Command "[math]::Round((Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory / 1GB, 1)" 2^>nul`) do set "RAM_GB=%%R"
echo  - CPU logica detectada : %CPU_CORES% nucleos ^| Memoria RAM: %RAM_GB% GB

@REM 2. Estructura de carpetas y .env
echo  🔍 [2/6] VERIFICANDO CONFIGURACION (.env) Y NUCLEO DOCUMENTAL RAG...
if not exist ".\.env" (
    if exist ".\.env.example" (
        copy /Y ".\.env.example" ".\.env" >nul
        echo  - [AUTO-CONFIG] Archivo .env generado automaticamente desde .env.example.
    )
)
if not exist ".\logs" mkdir ".\logs"
if exist ".\RAG\normativas_chunks" (
    set "JULLBRAIN_RAG_HOST_PATH=./RAG"
    if not exist ".\RAG\modelos_ia\ollama" mkdir ".\RAG\modelos_ia\ollama"
    echo  - [OK] Corpus RAG local detectado en .\RAG
) else if exist "..\JullBrain\RAG" (
    set "JULLBRAIN_RAG_HOST_PATH=../JullBrain/RAG"
    if not exist "..\JullBrain\RAG\modelos_ia\ollama" mkdir "..\JullBrain\RAG\modelos_ia\ollama"
    echo  - [OK] Nucleo JullBrain detectado en ..\JullBrain\RAG
) else (
    set "JULLBRAIN_RAG_HOST_PATH=./RAG"
    for %%D in ("datos_brutos" "Informacion_docling_rag" "normativas_chunks" "modelos_ia\ollama" "notebooks_db" "dictamenes_preliminares") do (
        if not exist ".\RAG\%%~D" mkdir ".\RAG\%%~D"
    )
    echo  - [AUTO-CONFIG] Estructura local .\RAG creada y configurada.
)

@REM 3. Compilador Rust (cargo / rustc)
echo  🔍 [3/6] VERIFICANDO TOOLCHAIN RUST (rustc / cargo)...
where cargo >nul 2>nul
if errorlevel 1 (
    echo  - [FALTA] Rust no detectado. Instalando automaticamente via winget...
    where winget >nul 2>nul
    if not errorlevel 1 (
        winget install --id Rustlang.Rustup -e --accept-package-agreements --accept-source-agreements
        if exist "%USERPROFILE%\.cargo\bin\rustup.exe" (
            "%USERPROFILE%\.cargo\bin\rustup.exe" default stable-x86_64-pc-windows-msvc
            set "PATH=%USERPROFILE%\.cargo\bin;%PATH%"
        )
    ) else (
        echo  - [ERROR] winget no disponible para instalar Rust automaticamente.
    )
) else (
    for /f "tokens=*" %%V in ('rustc --version 2^>nul') do echo  - [OK] %%V
)

set "HAS_CARGO_CACHE=0"
if exist "%USERPROFILE%\.cargo\registry\cache" set "HAS_CARGO_CACHE=1"
if "%HAS_CARGO_CACHE%"=="0" (
    where cargo >nul 2>nul
    if not errorlevel 1 (
        echo  - [AUTO-CONFIG] Descargando cache local de dependencias Rust (cargo fetch)...
        cargo fetch >nul 2>nul && set "HAS_CARGO_CACHE=1"
    )
)

@REM 4. Enlazador C++ de Windows (link.exe / Visual Studio Build Tools)
echo  🔍 [4/6] VERIFICANDO ENLAZADOR NATIVO WINDOWS C++ (link.exe)...
call :LOAD_MSVC_ENV
where link.exe >nul 2>nul
if errorlevel 1 (
    echo  - [FALTA] Enlazador MSVC ^(link.exe^) no encontrado. Instalando Visual Studio Build Tools...
    where winget >nul 2>nul
    if not errorlevel 1 (
        winget install --id Microsoft.VisualStudio.2022.BuildTools -e --accept-package-agreements --accept-source-agreements --override "--quiet --wait --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended"
        call :LOAD_MSVC_ENV
    )
    where link.exe >nul 2>nul
    if not errorlevel 1 (
        echo  - [OK] Enlazador C++ configurado exitosamente.
    ) else (
        echo  - [AVISO] link.exe aun no activo en esta sesion ^(puedes usar Podman o reabrir la consola tras finalizar Build Tools^).
    )
) else (
    echo  - [OK] Enlazador nativo C++ ^(link.exe^) disponible.
)

@REM 5. Motor Local de IA (Ollama + Modelos 100% IBM Granite)
echo  🔍 [5/6] VERIFICANDO MOTOR IA LOCAL (Ollama + Modelos IBM Granite)...
where ollama >nul 2>nul
if errorlevel 1 (
    echo  - [FALTA] Ollama no detectado. Instalando automaticamente via winget...
    where winget >nul 2>nul
    if not errorlevel 1 (
        winget install --id Ollama.Ollama -e --accept-package-agreements --accept-source-agreements
        if exist "%LOCALAPPDATA%\Programs\Ollama" set "PATH=%LOCALAPPDATA%\Programs\Ollama;%PATH%"
    )
)
where ollama >nul 2>nul
if not errorlevel 1 (
    call :ENSURE_OLLAMA_SERVICE
    call :ENSURE_IBM_MODELS_LOCAL
)

@REM 6. Podman Rootless (Opcional para modo contenedor aislado)
echo  🔍 [6/6] VERIFICANDO PODMAN ROOTLESS...
where podman >nul 2>nul
if errorlevel 1 (
    echo  - [FALTA] Podman no detectado. Instalando RedHat.Podman via winget...
    where winget >nul 2>nul
    if not errorlevel 1 (
        winget install --id RedHat.Podman -e --accept-package-agreements --accept-source-agreements
        if exist "%ProgramFiles%\RedHat\Podman" set "PATH=%ProgramFiles%\RedHat\Podman;%PATH%"
    )
) else (
    for /f "tokens=*" %%P in ('podman --version 2^>nul') do echo  - [OK] %%P
)
exit /b 0

:LOAD_MSVC_ENV
where link.exe >nul 2>nul
if not errorlevel 1 exit /b 0
set "VSWHERE=%ProgramFiles(x86)%\Microsoft Visual Studio\Installer\vswhere.exe"
if exist "%VSWHERE%" (
    for /f "usebackq tokens=*" %%I in (`"%VSWHERE%" -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath 2^>nul`) do (
        if exist "%%I\VC\Auxiliary\Build\vcvars64.bat" (
            call "%%I\VC\Auxiliary\Build\vcvars64.bat" >nul 2>nul
            exit /b 0
        )
    )
)
exit /b 0

:ENSURE_OLLAMA_SERVICE
where ollama >nul 2>nul
if errorlevel 1 exit /b 0
powershell -NoProfile -Command "try { $null = Invoke-WebRequest -Uri 'http://127.0.0.1:11434/api/tags' -TimeoutSec 2 -UseBasicParsing; exit 0 } catch { exit 1 }" >nul 2>nul
if errorlevel 1 (
    echo  - [AUTO-START] Iniciando servicio local Ollama en 127.0.0.1:11434...
    start "" /B ollama serve >nul 2>nul
    timeout /t 3 /nobreak >nul
)
exit /b 0

:ENSURE_IBM_MODELS_LOCAL
set "HAS_IBM_LLM=0"
set "HAS_IBM_GUARD=0"
set "HAS_IBM_EMB=0"
for /f "tokens=1" %%M in ('ollama list 2^>nul') do (
    echo %%M | findstr /I "granite3.3 granite3.2 granite4 granite:" >nul && set "HAS_IBM_LLM=1"
    echo %%M | findstr /I "guardian" >nul && set "HAS_IBM_GUARD=1"
    echo %%M | findstr /I "granite-embedding" >nul && set "HAS_IBM_EMB=1"
)
if "%HAS_IBM_LLM%"=="1" (
    echo  - [OK] Modelo Generador IBM Granite detectado en boveda local.
) else (
    echo  - [AUTO-INSTALL] Descargando modelo generador IBM Granite ^(granite4:micro^)...
    ollama pull granite4:micro
)
if "%HAS_IBM_GUARD%"=="1" (
    echo  - [OK] Modelo Guardrail IBM Granite Guardian detectado en boveda local.
) else (
    echo  - [AUTO-INSTALL] Descargando guardrail IBM Granite Guardian ^(granite3-guardian:2b^)...
    ollama pull granite3-guardian:2b
)
if "%HAS_IBM_EMB%"=="1" (
    echo  - [OK] Modelo Embeddings IBM Granite ^(768d^) detectado en boveda local.
) else (
    echo  - [AUTO-INSTALL] Descargando embeddings IBM Granite ^(granite-embedding:278m^)...
    ollama pull granite-embedding:278m
)
exit /b 0

:ENSURE_PODMAN_READY
where podman >nul 2>nul
if errorlevel 1 (
    echo [ERROR] Podman no disponible aun en esta sesion.
    exit /b 1
)
podman info >nul 2>nul
if errorlevel 1 (
    echo [PODMAN] Verificando / inicializando Podman Machine...
    podman machine inspect >nul 2>nul
    if errorlevel 1 podman machine init
    podman machine start
    if errorlevel 1 exit /b 1
)
exit /b 0
