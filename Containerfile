# ==============================================================================
# JullAssist v1.0.0 — Containerfile Nativo para Podman (Windows & Linux Rootless)
# Stack Dual IA: IBM (Granite 3.3 8B + Embedding R2 + Guardian 6D) + Microsoft (Phi-4)
# Frontend: Astro v5 Portal Jurídico (Estilo ChatGPT / Claude)
# Alimentado por el Núcleo RAG/ de https://github.com/julljoll/JullBrain.git
# ==============================================================================

# ─── Etapa 1: Compilación del Portal Web Astro v5 ───
FROM docker.io/library/node:22-alpine AS frontend-builder
WORKDIR /app/frontend
COPY frontend/package*.json ./
RUN npm install
COPY frontend/ ./
RUN npm run build

# ─── Etapa 2: Runtime Python & Enclave Podman Rootless ───
FROM docker.io/library/python:3.12-slim

LABEL maintainer="Jull Ortiz — JullAssist & JullBrain Legal-RAG"
LABEL org.opencontainers.image.title="JullAssist Legal-RAG Dual (IBM Granite + Microsoft Phi-4)"
LABEL org.opencontainers.image.version="1.0.0"
LABEL org.opencontainers.image.source="https://github.com/julljoll/JullBrain.git"
LABEL io.containers.autoupdate="local"

# 1. Variables de Entorno Zero-Trust y Bóveda Criptográfica Local
ENV PYTHONDONTWRITEBYTECODE=1 \
    PYTHONUNBUFFERED=1 \
    PIP_NO_CACHE_DIR=1 \
    PIP_DISABLE_PIP_VERSION_CHECK=1 \
    JULLASSIST_ENV=podman \
    JULLASSIST_PORT=8090 \
    JULLBRAIN_RAG_PATH=/app/RAG \
    JULLASSIST_MODEL_VAULT=/app/RAG/modelos_ia \
    HF_HOME=/app/RAG/modelos_ia/huggingface \
    SENTENCE_TRANSFORMERS_HOME=/app/RAG/modelos_ia/granite_embeddings \
    TORCH_HOME=/app/RAG/modelos_ia/torch \
    OLLAMA_MODELS=/app/RAG/modelos_ia/ollama \
    HF_HUB_DISABLE_TELEMETRY=1 \
    HF_HUB_DISABLE_XET_STORAGE=1 \
    DO_NOT_TRACK=1 \
    ANONYMIZED_TELEMETRY=False \
    OMP_NUM_THREADS=4 \
    MKL_NUM_THREADS=4

# 2. Dependencias mínimas del sistema
RUN apt-get update && apt-get install -y --no-install-recommends \
    curl \
    ca-certificates \
    git \
    libgomp1 \
    && rm -rf /var/lib/apt/lists/*

# 3. Usuario sin privilegios compatible con Podman Rootless (--userns=keep-id)
RUN groupadd -g 10001 jullassist && \
    useradd -u 10001 -g jullassist -m -s /bin/bash jullassist

WORKDIR /app

# 4. Instalación de dependencias Python
COPY requirements.txt /app/requirements.txt
RUN pip install --upgrade pip && \
    pip install --no-cache-dir -r /app/requirements.txt

# 5. Copia del código fuente del Asistente Jurídico y artefactos de Astro
COPY --chown=jullassist:jullassist . /app
COPY --from=frontend-builder --chown=jullassist:jullassist /app/frontend/dist /app/frontend/dist

# 6. Estructura del núcleo RAG/ compatible con JullBrain
RUN mkdir -p \
    /app/RAG/datos_brutos \
    /app/RAG/Informacion_docling_rag \
    /app/RAG/normativas_chunks \
    /app/RAG/modelos_ia/granite_embeddings \
    /app/RAG/modelos_ia/granite_llm \
    /app/RAG/modelos_ia/granite_guardian \
    /app/RAG/modelos_ia/microsoft_phi \
    /app/RAG/modelos_ia/huggingface \
    /app/RAG/modelos_ia/torch \
    /app/RAG/modelos_ia/ollama \
    /app/RAG/notebooks_db \
    /app/RAG/lightrag_db \
    /app/logs && \
    chown -R jullassist:jullassist /app && \
    chmod -R g+rwX /app/RAG /app/logs

USER jullassist

EXPOSE 8090

HEALTHCHECK --interval=30s --timeout=10s --start-period=10s --retries=3 \
    CMD curl -fsS http://localhost:8090/health || exit 1

CMD ["uvicorn", "app:app", "--host", "0.0.0.0", "--port", "8090"]

