#!/usr/bin/env bash
# ==============================================================================
# JullAssist v2.0.0 — Orquestador Nativo Podman Rootless para Kali Linux / Linux
# Stack 100% IBM: Rust Core + Granite 3.3 8B + Guardian 6D + Carbon UI
# Uso interactivo: ./orquestador_JullAssist.sh
# Uso directo    : ./orquestador_JullAssist.sh [--up|--models|--sync|--test|--audit|--down]
# ==============================================================================
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "${SCRIPT_DIR}"

export HF_HUB_DISABLE_TELEMETRY=1
export HF_HUB_DISABLE_XET_STORAGE=1
export DO_NOT_TRACK=1
export ANONYMIZED_TELEMETRY=False

# 1. Proteger modo Podman Rootless (evitar ejecución accidental como root)
if [ "${EUID:-$(id -u)}" -eq 0 ]; then
  echo "[ALERTA] No ejecutes este script con sudo/root."
  echo "         JullAssist está endurecido para Podman Rootless bajo tu usuario normal."
  exit 1
fi

check_prerequisites() {
  local missing=0
  if ! command -v podman >/dev/null 2>&1; then
    echo "[ERROR] podman no está instalado."
    missing=1
  fi

  if [ "${missing}" -eq 0 ]; then
    if podman compose version >/dev/null 2>&1; then
      COMPOSE_CMD=(podman compose)
    elif command -v podman-compose >/dev/null 2>&1; then
      COMPOSE_CMD=(podman-compose)
    else
      echo "[ERROR] Falta 'podman compose' o 'podman-compose'."
      missing=1
    fi
  fi

  local cur_user="${USER:-$(id -un)}"
  if [ ! -f /etc/subuid ] || ! grep -q "^${cur_user}:" /etc/subuid 2>/dev/null; then
    echo "[ERROR] El usuario '${cur_user}' no tiene rangos configurados en /etc/subuid."
    missing=1
  fi
  if [ ! -f /etc/subgid ] || ! grep -q "^${cur_user}:" /etc/subgid 2>/dev/null; then
    echo "[ERROR] El usuario '${cur_user}' no tiene rangos configurados en /etc/subgid."
    missing=1
  fi

  if ! command -v pasta >/dev/null 2>&1 && ! command -v slirp4netns >/dev/null 2>&1; then
    echo "[AVISO] No se encontró 'pasta' (passt) ni 'slirp4netns' para red Rootless."
    missing=1
  fi

  if ! command -v fuse-overlayfs >/dev/null 2>&1; then
    echo "[AVISO] 'fuse-overlayfs' no está instalado (recomendado en Kali Live USB / VMs)."
  fi

  if [ "${missing}" -ne 0 ]; then
    echo ""
    echo "Instala y habilita Podman Rootless en Kali Linux ejecutando:"
    echo "  sudo apt update && sudo apt install -y podman podman-compose uidmap passt slirp4netns fuse-overlayfs"
    echo "  sudo usermod --add-subuids 100000-165535 --add-subgids 100000-165535 \"${cur_user}\""
    echo "  podman system migrate"
    exit 1
  fi
}

prepare_directories() {
  mkdir -p "${SCRIPT_DIR}/logs"
  if [ -n "${JULLBRAIN_RAG_HOST_PATH:-}" ]; then
    RAG_PATH="${JULLBRAIN_RAG_HOST_PATH}"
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
  echo "[OK] Corpus RAG vinculado en: ${JULLBRAIN_RAG_HOST_PATH}"
}

action_up() {
  check_prerequisites
  prepare_directories
  echo "[PODMAN] Construyendo y levantando enclave Rootless (127.0.0.1:${JULLASSIST_PORT:-8090})..."
  "${COMPOSE_CMD[@]}" -f podman-compose.yml up -d --build
  echo "[OK] Portal IBM Carbon activo en http://127.0.0.1:${JULLASSIST_PORT:-8090}"
}

action_models() {
  check_prerequisites
  bash "${SCRIPT_DIR}/bootstrap_podman_models.sh"
}

action_sync() {
  check_prerequisites
  podman exec jullassist-core /usr/local/bin/jullassist sync
}

action_test() {
  check_prerequisites
  echo "[QA] Ejecutando suite cargo test --workspace dentro de Podman..."
  podman build --target tester -f Containerfile -t localhost/jullassist-tester:2.0.0 .
  echo "[OK] Suite QA Rust aprobada en entorno aislado."
}

action_audit() {
  check_prerequisites
  podman exec jullassist-core /usr/local/bin/jullassist verify-audit
}

action_down() {
  check_prerequisites
  "${COMPOSE_CMD[@]}" -f podman-compose.yml down
  echo "[OK] Enclave Podman Rootless detenido."
}

case "${1:-}" in
  --up)     action_up; exit 0 ;;
  --models) action_models; exit 0 ;;
  --sync)   action_sync; exit 0 ;;
  --test)   action_test; exit 0 ;;
  --audit)  action_audit; exit 0 ;;
  --down)   action_down; exit 0 ;;
  "")       ;;
  *)
    echo "Uso: $0 [--up|--models|--sync|--test|--audit|--down]"
    exit 1
    ;;
esac

echo "========================================================================================="
echo " ⚖️  JULLASSIST v2.0.0 — ASISTENTE JURIDICO RAG 100% IBM (RUST + PODMAN ROOTLESS)"
echo " 🐉  Perfil Linux / Kali Linux (Loopback seguro 127.0.0.1:8090)"
echo "========================================================================================="
echo ""
echo " [1] Construir y levantar enclave Podman Rootless"
echo " [2] Aprovisionar modelos 100% IBM Granite en Ollama"
echo " [3] Sincronizar y sellar corpus RAG/ de JullBrain (SHA-256)"
echo " [4] Ejecutar suite QA Rust en contenedor aislado (--target tester)"
echo " [5] Verificar cadena de custodia HMAC-SHA256"
echo " [6] Detener enclave Podman Rootless"
echo " [0] Salir"
echo ""
read -r -p "Seleccione una opcion [0-6]: " OPT

case "${OPT}" in
  1) action_up ;;
  2) action_models ;;
  3) action_sync ;;
  4) action_test ;;
  5) action_audit ;;
  6) action_down ;;
  0) exit 0 ;;
  *) echo "Opcion invalida."; exit 1 ;;
esac
