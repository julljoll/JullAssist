@echo off
@REM ==============================================================================
@REM 🏛️ JULLASSIST & JULLBRAIN - ENCABEZADO CANÓNICO ARCHIVO SCRIPT (.BAT)
@REM ==============================================================================
@REM Proyecto         : JullAssist / Jullbrain (Asistente Jurídico RAG Dual en Podman)
@REM Idea Principal   : Asistente Jurídico RAG alimentado por el núcleo forense de JullBrain,
@REM                    combinando modelos IA de IBM (Granite 3.3 / Guardian) y Microsoft (Phi-4).
@REM Autor            : Jull Ortiz
@REM Rol Profesional  : Abogado - Diseñador UX/UI Especializado en LegalTech & Forense Digital
@REM Certificación UX : IBM Enterprise Design Thinking / IBM UX Design Professional
@REM Sitio Web        : http://www.sha256.us/
@REM Stack Tecnológico: IBM Docling (CPU), IBM Granite 3.3, Granite Embedding R2,
@REM                    IBM Granite Guardian (Ciberseguridad & Anti-Alucinaciones),
@REM                    Microsoft Phi-4 (Verificador Stanford RegLab), Google Antigravity, Podman, SHA-256.
@REM Leyes Nacionales : Ley Delitos Informáticos (G.O. 37.313) | Ley Mensajes de Datos y Firmas (G.O. 37.072)
@REM                    Ley de Infogobierno (G.O. 40.274) | Decreto CENIF (G.O. 39.847) | Normativas SUSCERTE
@REM                    Manual Único de Cadena de Custodia (MP/CICPC 2017) | COPP | Código Penal
@REM Estándares Int.  : ISO/IEC 27001:2022 | ISO/IEC 27002:2022 | ISO/IEC 27037:2012 | ISO/IEC 27042:2015
@REM                    UNE 197010:2015 | NIST SP 800-101 / 800-86 | ACPO v5 | RFC 3227 | SWGDE
@REM Licencia         : Apache 2.0
@REM ==============================================================================

chcp 65001 >nul 2>nul
cd /d "%~dp0"
title JullAssist v1.0.0 - Asistente Juridico RAG Dual (IBM Granite + Microsoft Phi-4) en Podman

set "HF_HUB_DISABLE_TELEMETRY=1"
set "HF_HUB_DISABLE_XET_STORAGE=1"
set "DO_NOT_TRACK=1"
set "ANONYMIZED_TELEMETRY=False"

set "PY_EXE=python"
if exist "..\JullBrain\docling_env\Scripts\python.exe" set "PY_EXE=..\JullBrain\docling_env\Scripts\python.exe"
if exist "%LOCALAPPDATA%\Python\pythoncore-3.14-64\python.exe" set "PY_EXE=%LOCALAPPDATA%\Python\pythoncore-3.14-64\python.exe"

echo =========================================================================================
echo  ⚖️  JULLASSIST v1.0.0 — ASISTENTE JURIDICO RAG DUAL (IBM GRANITE + MICROSOFT PHI-4)
echo  🔗  Fuente de Datos y Parametros: https://github.com/julljoll/JullBrain.git
echo  🦭  Entorno de Ejecucion Nativo : Podman Rootless Enclave (Puerto 8090)
echo =========================================================================================
echo.
echo  [1] Levantar Asistente Juridico en Podman (podman compose up -d --build)
echo  [2] Aprovisionar Modelos IBM Granite 3.3 + Microsoft Phi-4 en Podman (Ollama Vault)
echo  [3] Sincronizar y Auditar Corpus RAG/ preparado por JullBrain
echo  [4] Iniciar Portal Web JullAssist en modo Local (http://localhost:8090)
echo  [5] Ejecutar Suite de Pruebas Forenses y Anti-Alucinacion (Stanford RegLab)
echo  [0] Salir
echo.
set /p "OPT=Seleccione una opcion [0-5]: "

if "%OPT%"=="1" (
    echo.
    echo [PODMAN] Construyendo e iniciando contenedores rootless jullassist-core y jullassist-ollama...
    podman build -f Containerfile -t localhost/jullassist-dual-rag:1.0.0 .
    podman compose -f podman-compose.yml up -d
    echo [OK] Asistente Juridico activo en http://localhost:8090
    pause
    exit /b 0
)
if "%OPT%"=="2" (
    echo.
    echo [MODELOS IA] Descargando modelos IBM Granite 3.3, Granite Guardian y Microsoft Phi-4 en Podman...
    podman exec jullassist-ollama ollama pull granite3.3:8b
    podman exec jullassist-ollama ollama pull granite3.2-guardian:5b
    podman exec jullassist-ollama ollama pull granite-embedding:278m
    podman exec jullassist-ollama ollama pull phi4:14b
    pause
    exit /b 0
)
if "%OPT%"=="3" (
    "%PY_EXE%" sync_jullbrain.py
    pause
    exit /b 0
)
if "%OPT%"=="4" (
    "%PY_EXE%" app.py
    pause
    exit /b 0
)
if "%OPT%"=="5" (
    "%PY_EXE%" -m unittest discover -s tests -v
    pause
    exit /b 0
)
exit /b 0
