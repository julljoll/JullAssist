#!/usr/bin/env bash
# ==============================================================================
# JullAssist v2.0.0 — Orquestador Inteligente Linux / Kali Linux (Auto-Scan)
# Escanea el equipo, instala/configura dependencias faltantes y lanza JullAssist
# Uso interactivo: ./orquestador_JullAssist.sh
# Uso directo    : ./orquestador_JullAssist.sh [--scan-only|--local|--up|--models|--sync|--test|--audit|--down]
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "${SCRIPT_DIR}"

export HF_HUB_DISABLE_TELEMETRY=1
export HF_HUB_DISABLE_XET_STORAGE=1
export DO_NOT_TRACK=1
export ANONYMIZED_TELEMETRY=False

if [ -f "${HOME}/.cargo/env" ]; then
  # shellcheck disable=SC1091
  source "${HOME}/.cargo/env"
fi

# Proteger modo Rootless (no ejecutar todo el script como root)
if [ "${EUID:-$(id -u)}" -eq 0 ]; then
  echo "[ALERTA] No ejecutes este orquestador directamente con sudo/root."
  echo "         Ejecútalo con tu usuario normal; el script solicitará sudo solo si necesita instalar paquetes."
  exit 1
fi

CPU_CORES="$(nproc 2>/dev/null || echo 4)"
RAM_GB="$(awk '/MemTotal/ {printf "%.1f", $2/1024/1024}' /proc/meminfo 2>/dev/null || echo "N/D")"
COMPOSE_CMD=()
HAS_CARGO_CACHE=0

install_linux_packages() {
  local pkgs=("$@")
  if [ "${#pkgs[@]}" -eq 0 ]; then
    return 0
  fi
  echo " - [AUTO-INSTALL] Instalando paquetes faltantes del sistema: ${pkgs[*]}"
  if command -v apt-get >/dev/null 2>&1; then
    sudo apt-get update && sudo apt-get install -y "${pkgs[@]}"
  elif command -v dnf >/dev/null 2>&1; then
    sudo dnf install -y "${pkgs[@]}"
  elif command -v pacman >/dev/null 2>&1; then
    sudo pacman -Sy --noconfirm "${pkgs[@]}"
  else
    echo " - [AVISO] Gestor de paquetes no reconocido; instala manualmente: ${pkgs[*]}"
  fi
}

prepare_directories_and_env() {
  if [ ! -f "${SCRIPT_DIR}/.env" ] && [ -f "${SCRIPT_DIR}/.env.example" ]; then
    cp "${SCRIPT_DIR}/.env.example" "${SCRIPT_DIR}/.env"
    echo " - [AUTO-CONFIG] Archivo .env creado automáticamente desde .env.example."
  fi

  mkdir -p "${SCRIPT_DIR}/logs"
  if [ -n "${JULLBRAIN_RAG_HOST_PATH:-}" ]; then
    RAG_PATH="${JULLBRAIN_RAG_HOST_PATH}"
  elif [ -d "${SCRIPT_DIR}/RAG/normativas_chunks" ] && [ "$(ls -A "${SCRIPT_DIR}/RAG/normativas_chunks" 2>/dev/null)" ]; then
    RAG_PATH="./RAG"
  elif [ -d "${SCRIPT_DIR}/../JullBrain/RAG" ]; then
    RAG_PATH="../JullBrain/RAG"
  else
    RAG_PATH="./RAG"
  fi
  export JULLBRAIN_RAG_HOST_PATH="${RAG_PATH}"
  mkdir -p \
    "${RAG_PATH}/datos_brutos" \
    "${RAG_PATH}/Informacion_docling_rag" \
    "${RAG_PATH}/normativas_chunks" \
    "${RAG_PATH}/modelos_ia/ollama" \
    "${RAG_PATH}/notebooks_db"
  echo " - [OK] Núcleo RAG configurado en: ${JULLBRAIN_RAG_HOST_PATH}"
}

ensure_ollama_local_and_models() {
  if ! command -v ollama >/dev/null 2>&1; then
    echo " - [FALTA] Ollama local no detectado. Instalando Ollama automáticamente..."
    if command -v curl >/dev/null 2>&1; then
      curl -fsSL https://ollama.com/install.sh | sh || echo " - [AVISO] No se pudo instalar Ollama local (se usará contenedor Podman)."
    fi
  fi

  if command -v ollama >/dev/null 2>&1; then
    if ! curl -fsS --max-time 2 http://127.0.0.1:11434/api/tags >/dev/null 2>&1; then
      echo " - [AUTO-START] Iniciando servicio local Ollama en 127.0.0.1:11434..."
      nohup ollama serve >/dev/null 2>&1 &
      sleep 3
    fi

    local models_list
    models_list="$(ollama list 2>/dev/null || true)"
    if echo "${models_list}" | grep -Eqi "granite3\.3|granite3\.2|granite4|granite:"; then
      echo " - [OK] Modelo Generador IBM Granite detectado en bóveda local."
    else
      echo " - [AUTO-INSTALL] Descargando modelo generador IBM Granite (granite4:micro)..."
      ollama pull granite4:micro || true
    fi

    if echo "${models_list}" | grep -qi "guardian"; then
      echo " - [OK] Modelo Guardrail IBM Granite Guardian detectado en bóveda local."
    else
      echo " - [AUTO-INSTALL] Descargando guardrail IBM Granite Guardian (granite3-guardian:2b)..."
      ollama pull granite3-guardian:2b || true
    fi

    if echo "${models_list}" | grep -qi "granite-embedding"; then
      echo " - [OK] Modelo Embeddings IBM Granite (768d) detectado en bóveda local."
    else
      echo " - [AUTO-INSTALL] Descargando embeddings IBM Granite (granite-embedding:278m)..."
      ollama pull granite-embedding:278m || true
    fi
  fi
}

scan_and_autoconfig_system() {
  echo "========================================================================================="
  echo " 🔍 [1/5] ESCANEANDO HARDWARE Y SISTEMA OPERATIVO (LINUX / KALI)..."
  echo "========================================================================================="
  local distro="Linux"
  if [ -f /etc/os-release ]; then
    distro="$(. /etc/os-release && echo "${PRETTY_NAME:-Linux}")"
  fi
  echo " - Sistema detectado : ${distro}"
  echo " - CPU / Memoria RAM : ${CPU_CORES} núcleos | ${RAM_GB} GB RAM"

  echo " 🔍 [2/5] VERIFICANDO CONFIGURACIÓN (.env) Y NÚCLEO DOCUMENTAL RAG..."
  prepare_directories_and_env

  echo " 🔍 [3/5] ESCANEANDO DEPENDENCIAS DE SISTEMA Y PODMAN ROOTLESS..."
  local missing_pkgs=()
  command -v curl >/dev/null 2>&1 || missing_pkgs+=(curl ca-certificates)
  command -v cc >/dev/null 2>&1 || missing_pkgs+=(build-essential pkg-config)
  command -v podman >/dev/null 2>&1 || missing_pkgs+=(podman)
  if ! podman compose version >/dev/null 2>&1 && ! command -v podman-compose >/dev/null 2>&1; then
    missing_pkgs+=(podman-compose)
  fi
  command -v newuidmap >/dev/null 2>&1 || missing_pkgs+=(uidmap)
  if ! command -v pasta >/dev/null 2>&1 && ! command -v slirp4netns >/dev/null 2>&1; then
    missing_pkgs+=(passt slirp4netns)
  fi
  command -v fuse-overlayfs >/dev/null 2>&1 || missing_pkgs+=(fuse-overlayfs)

  if [ "${#missing_pkgs[@]}" -gt 0 ]; then
    install_linux_packages "${missing_pkgs[@]}"
  else
    echo " - [OK] Paquetes base, compilador C y Podman Rootless instalados."
  fi

  local cur_user="${USER:-$(id -un)}"
  if [ ! -f /etc/subuid ] || ! grep -q "^${cur_user}:" /etc/subuid 2>/dev/null || \
     [ ! -f /etc/subgid ] || ! grep -q "^${cur_user}:" /etc/subgid 2>/dev/null; then
    echo " - [AUTO-CONFIG] Configurando subuid/subgid Rootless para '${cur_user}'..."
    sudo usermod --add-subuids 100000-165535 --add-subgids 100000-165535 "${cur_user}"
    podman system migrate || true
  else
    echo " - [OK] Rangos Rootless (/etc/subuid y /etc/subgid) verificados."
  fi

  if podman compose version >/dev/null 2>&1; then
    COMPOSE_CMD=(podman compose)
  elif command -v podman-compose >/dev/null 2>&1; then
    COMPOSE_CMD=(podman-compose)
  fi

  echo " 🔍 [4/5] VERIFICANDO TOOLCHAIN RUST (rustc / cargo)..."
  if ! command -v cargo >/dev/null 2>&1; then
    echo " - [FALTA] Rust no detectado. Instalando automáticamente con rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --default-toolchain stable
    # shellcheck disable=SC1091
    source "${HOME}/.cargo/env"
  fi
  echo " - [OK] $(rustc --version 2>/dev/null || echo 'Rust listo')"

  if [ -d "${HOME}/.cargo/registry/cache" ]; then
    HAS_CARGO_CACHE=1
  else
    echo " - [AUTO-CONFIG] Pre-cargando dependencias Rust en caché local (cargo fetch)..."
    cargo fetch >/dev/null 2>&1 && HAS_CARGO_CACHE=1 || true
  fi

  echo " 🔍 [5/5] VERIFICANDO MOTOR IA LOCAL (Ollama + Modelos IBM Granite)..."
  ensure_ollama_local_and_models
}

action_local() {
  if [ "${HAS_CARGO_CACHE}" -eq 1 ]; then
    cargo run --release --offline --bin jullassist -- serve --host 127.0.0.1 --port "${JULLASSIST_PORT:-8090}"
  else
    cargo run --release --bin jullassist -- serve --host 127.0.0.1 --port "${JULLASSIST_PORT:-8090}"
  fi
}

action_up() {
  echo "[PODMAN] Construyendo y levantando enclave Rootless (127.0.0.1:${JULLASSIST_PORT:-8090})..."
  "${COMPOSE_CMD[@]}" -f podman-compose.yml up -d --build
  echo "[OK] Portal Jurídico activo en http://127.0.0.1:${JULLASSIST_PORT:-8090}"
}

action_models() {
  if podman ps --format "{{.Names}}" 2>/dev/null | grep -q "^jullassist-ollama$"; then
    bash "${SCRIPT_DIR}/bootstrap_podman_models.sh"
  elif command -v ollama >/dev/null 2>&1; then
    ollama pull granite3.3:8b
    ollama pull granite3.2-guardian:5b
    ollama pull granite-embedding:278m
  else
    bash "${SCRIPT_DIR}/bootstrap_podman_models.sh"
  fi
}

action_sync() {
  if command -v cargo >/dev/null 2>&1; then
    cargo run --release --offline --bin jullassist -- sync || cargo run --release --bin jullassist -- sync
  else
    podman exec jullassist-core /usr/local/bin/jullassist sync
  fi
}

action_test() {
  if command -v cargo >/dev/null 2>&1 && command -v cc >/dev/null 2>&1; then
    echo "[QA] Ejecutando cargo test --workspace..."
    cargo test --workspace --offline || cargo test --workspace
  else
    echo "[QA] Ejecutando suite QA Rust dentro de Podman..."
    podman build --target tester -f Containerfile -t localhost/jullassist-tester:2.0.0 .
  fi
  echo "[OK] Suite QA Rust aprobada."
}

action_audit() {
  if command -v cargo >/dev/null 2>&1; then
    cargo run --release --offline --bin jullassist -- verify-audit || cargo run --release --bin jullassist -- verify-audit
  else
    podman exec jullassist-core /usr/local/bin/jullassist verify-audit
  fi
}

action_down() {
  "${COMPOSE_CMD[@]}" -f podman-compose.yml down
  echo "[OK] Enclave Podman Rootless detenido."
}

# Ejecutar siempre el auto-escaneo e instalación/configuración al arrancar
scan_and_autoconfig_system

case "${1:-}" in
  --scan-only) exit 0 ;;
  --local)     action_local; exit 0 ;;
  --up)        action_up; exit 0 ;;
  --models)    action_models; exit 0 ;;
  --sync)      action_sync; exit 0 ;;
  --test)      action_test; exit 0 ;;
  --audit)     action_audit; exit 0 ;;
  --down)      action_down; exit 0 ;;
  "")          ;;
  *)
    echo "Uso: $0 [--scan-only|--local|--up|--models|--sync|--test|--audit|--down]"
    exit 1
    ;;
esac

echo ""
echo "========================================================================================="
echo " ⚖️  JULLASSIST v2.0.0 — ASISTENTE JURÍDICO HARVEY 100% IBM (RUST + LOCAL / PODMAN)"
echo " 🐉  Equipo Escaneado: ${CPU_CORES} núcleos CPU | RAM: ${RAM_GB} GB | Corpus: ${JULLBRAIN_RAG_HOST_PATH}"
echo "========================================================================================="
echo ""
echo " [1] Iniciar JullAssist 100% Local (Rust Nativo + Ollama Local 127.0.0.1:8090)"
echo " [2] Construir y levantar enclave Podman Rootless"
echo " [3] Aprovisionar modelos 100% IBM Granite completos (8B / Guardian / Embedding)"
echo " [4] Ejecutar suite QA Forense en Rust"
echo " [5] Sincronizar y sellar corpus RAG/ de JullBrain (SHA-256)"
echo " [6] Verificar cadena de custodia HMAC-SHA256"
echo " [7] Detener enclave Podman Rootless"
echo " [0] Salir"
echo ""
read -r -p "Seleccione una opción [0-7]: " OPT

case "${OPT}" in
  1) action_local ;;
  2) action_up ;;
  3) action_models ;;
  4) action_test ;;
  5) action_sync ;;
  6) action_audit ;;
  7) action_down ;;
  0) exit 0 ;;
  *) echo "Opción inválida."; exit 1 ;;
esac
