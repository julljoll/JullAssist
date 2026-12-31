#!/usr/bin/env bash
# ==============================================================================
# bootstrap_podman_models.sh — Aprovisionamiento Local 100% IBM en Podman
# Descarga los pesos en ../JullBrain/RAG/modelos_ia/ollama para operación Offline
# ==============================================================================
set -euo pipefail

CONTAINER_NAME="${1:-jullassist-ollama}"

echo "=============================================================================="
echo " 🏛️ JullAssist v2.0 — Aprovisionando Modelos 100% IBM en Podman"
echo " Contenedor destino: ${CONTAINER_NAME}"
echo "=============================================================================="

echo "[1/3] Descargando IBM Granite 3.3 8B Instruct (Generador Jurídico Determinista)..."
podman exec "${CONTAINER_NAME}" ollama pull granite3.3:8b

echo "[2/3] Descargando IBM Granite Guardian 3.2 5B (Guardrail Cognitivo 6D & Juez RAG)..."
podman exec "${CONTAINER_NAME}" ollama pull granite3.2-guardian:5b

echo "[3/3] Descargando IBM Granite Embedding (Vectores Semánticos 768d)..."
podman exec "${CONTAINER_NAME}" ollama pull granite-embedding:278m

echo "[OK] Modelos 100% IBM aprovisionados en RAG/modelos_ia/ollama."
