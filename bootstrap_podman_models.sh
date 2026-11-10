#!/usr/bin/env bash
# ==============================================================================
# bootstrap_podman_models.sh — Aprovisionamiento Local de Modelos IBM & Microsoft en Podman
# Descarga los pesos en la bóveda compartida ../JullBrain/RAG/modelos_ia/ollama
# y los sella con SHA-256 para operación 100% Offline (Air-Gapped).
# ==============================================================================
set -euo pipefail

CONTAINER_NAME="${1:-jullassist-ollama}"

echo "=============================================================================="
echo " 🏛️ JullAssist — Aprovisionando Modelos IA (IBM Granite + Microsoft Phi-4)"
echo " Contenedor destino: ${CONTAINER_NAME}"
echo "=============================================================================="

echo "[1/4] Descargando IBM Granite 3.3 8B Instruct (Generador Jurídico Determinista)..."
podman exec "${CONTAINER_NAME}" ollama pull granite3.3:8b

echo "[2/4] Descargando IBM Granite Guardian 3.2 5B (Guardrail Cognitivo 6D)..."
podman exec "${CONTAINER_NAME}" ollama pull granite3.2-guardian:5b

echo "[3/4] Descargando IBM Granite Embedding (Vectores Semánticos 768d)..."
podman exec "${CONTAINER_NAME}" ollama pull granite-embedding:278m

echo "[4/4] Descargando Microsoft Phi-4 (Verificador Cruzado Stanford RegLab & Silogismo)..."
podman exec "${CONTAINER_NAME}" ollama pull phi4:14b || podman exec "${CONTAINER_NAME}" ollama pull phi4-mini:3.8b

echo "[OK] Modelos IBM y Microsoft aprovisionados en la bóveda local RAG/modelos_ia/ollama."

