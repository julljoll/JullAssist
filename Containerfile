# ==============================================================================
# JullAssist v2.0.0 — Containerfile Multi-Etapa (Windows WSL2 & Kali Linux Rootless)
# Stack 100% IBM: Granite 3.3 8B + Embedding R2 + Guardian 6D + Carbon UI
# Etapas: builder (cache de dependencias) | tester (QA Rust aislado) | runtime (slim)
# ==============================================================================
FROM docker.io/library/rust:1-slim-bookworm AS builder

WORKDIR /build

# 1. Cacheo por capas de dependencias (evita recompilar crates externos)
COPY Cargo.toml Cargo.lock ./
COPY crates/jullassist-core/Cargo.toml crates/jullassist-core/Cargo.toml
COPY crates/jullassist-connector/Cargo.toml crates/jullassist-connector/Cargo.toml
COPY crates/jullassist-security/Cargo.toml crates/jullassist-security/Cargo.toml
COPY crates/jullassist-rag/Cargo.toml crates/jullassist-rag/Cargo.toml
COPY crates/jullassist-agent/Cargo.toml crates/jullassist-agent/Cargo.toml
COPY crates/jullassist-server/Cargo.toml crates/jullassist-server/Cargo.toml

RUN mkdir -p \
        crates/jullassist-core/src \
        crates/jullassist-connector/src \
        crates/jullassist-security/src \
        crates/jullassist-rag/src \
        crates/jullassist-agent/src \
        crates/jullassist-server/src && \
    printf '#![forbid(unsafe_code)]\n' > crates/jullassist-core/src/lib.rs && \
    printf '#![forbid(unsafe_code)]\n' > crates/jullassist-connector/src/lib.rs && \
    printf '#![forbid(unsafe_code)]\n' > crates/jullassist-security/src/lib.rs && \
    printf '#![forbid(unsafe_code)]\n' > crates/jullassist-rag/src/lib.rs && \
    printf '#![forbid(unsafe_code)]\n' > crates/jullassist-agent/src/lib.rs && \
    printf 'fn main() {}\n' > crates/jullassist-server/src/main.rs && \
    cargo build --release --locked --bin jullassist && \
    rm -rf crates target/release/deps/jullassist* target/release/deps/libjullassist* target/release/jullassist

# 2. Compilación real del workspace
COPY crates ./crates
RUN touch \
        crates/jullassist-core/src/lib.rs \
        crates/jullassist-connector/src/lib.rs \
        crates/jullassist-security/src/lib.rs \
        crates/jullassist-rag/src/lib.rs \
        crates/jullassist-agent/src/lib.rs \
        crates/jullassist-server/src/main.rs && \
    cargo build --release --locked --bin jullassist

# ------------------------------------------------------------------------------
# Etapa QA aislada: podman build --target tester -f Containerfile .
# ------------------------------------------------------------------------------
FROM builder AS tester
RUN cargo test --workspace --locked --no-fail-fast

# ------------------------------------------------------------------------------
# Etapa runtime mínima endurecida para Podman Rootless (UID 1000 / GID 0 g=u)
# ------------------------------------------------------------------------------
FROM docker.io/library/debian:bookworm-slim AS runtime

LABEL maintainer="Jull Ortiz — JullAssist & JullBrain Legal-RAG"
LABEL org.opencontainers.image.title="JullAssist Legal-RAG 100% IBM (Rust + Carbon)"
LABEL org.opencontainers.image.version="2.0.0"
LABEL org.opencontainers.image.source="https://github.com/julljoll/JullBrain.git"

ENV JULLASSIST_ENV=podman \
    JULLASSIST_PORT=8090 \
    JULLBRAIN_RAG_PATH=/app/RAG \
    JULLASSIST_MODEL_VAULT=/app/RAG/modelos_ia \
    HF_HOME=/app/RAG/modelos_ia/huggingface \
    OLLAMA_MODELS=/app/RAG/modelos_ia/ollama \
    HF_HUB_DISABLE_TELEMETRY=1 \
    HF_HUB_DISABLE_XET_STORAGE=1 \
    DO_NOT_TRACK=1 \
    ANONYMIZED_TELEMETRY=False

RUN apt-get update && apt-get install -y --no-install-recommends \
    ca-certificates \
    && rm -rf /var/lib/apt/lists/*

# UID 1000 coincide con el usuario estándar de Kali Linux y Podman Machine (WSL2)
# GID 0 + chmod g=u garantiza acceso con --userns=keep-id y montajes Rootless
RUN groupadd -g 1000 jullassist && \
    useradd -u 1000 -g 1000 -G 0 -m -s /usr/sbin/nologin jullassist

WORKDIR /app
COPY --from=builder /build/target/release/jullassist /usr/local/bin/jullassist
COPY --chown=1000:0 assistant_config.json /app/assistant_config.json

RUN mkdir -p \
    /app/RAG/datos_brutos \
    /app/RAG/Informacion_docling_rag \
    /app/RAG/normativas_chunks \
    /app/RAG/modelos_ia/granite_embeddings \
    /app/RAG/modelos_ia/granite_llm \
    /app/RAG/modelos_ia/granite_guardian \
    /app/RAG/modelos_ia/huggingface \
    /app/RAG/modelos_ia/ollama \
    /app/RAG/notebooks_db \
    /app/RAG/lightrag_db \
    /app/logs && \
    chown -R 1000:0 /app && \
    chmod -R g=u /app

USER 1000:1000
EXPOSE 8090

HEALTHCHECK --interval=30s --timeout=5s --start-period=5s --retries=3 \
    CMD ["/usr/local/bin/jullassist", "healthcheck", "--host", "127.0.0.1", "--port", "8090"]

ENTRYPOINT ["/usr/local/bin/jullassist"]
CMD ["serve", "--host", "0.0.0.0", "--port", "8090"]
