# 🧠 Instrucciones Maestras para Google Antigravity — JullAssist v2.0.0

Este repositorio contiene **JullAssist**, el Asistente Jurídico RAG (estilo **Harvey AI + Alexa Jurídica en Español**) escrito en **Rust**, ejecutado en **Podman Rootless**, diseñado con **IBM Carbon Design System v11** y alimentado por el núcleo documental y parámetros de [`JullBrain`](https://github.com/julljoll/JullBrain.git).

## Reglas Arquitectónicas Esenciales
1. **Tecnología de IA y Diseño 100% IBM (Cero Modelos de Terceros)**:
   - **Generación Jurídica**: `IBM Granite 3.3 8B Instruct` (`granite3.3:8b`, `temperature=0.0`, `top_p=0.05`, `seed=42`).
   - **Embeddings Semánticos**: `IBM Granite Embedding 311M Multilingual R2` (`768` dims, español nativo).
   - **Reranker Legal**: `IBM Granite Embedding Reranker R2` + Scorer Normativo en Rust.
   - **Guardrail Cognitivo 6D & Juez RAG**: `IBM Granite Guardian 3.2 5B` (`granite3.2-guardian:5b`, verificación independiente pre y post-inferencia *Stanford RegLab*: `ANCLADO` 🟢, `ABSTENCION` 🟡, `BLOQUEO/ALUCINACION` 🔴).
   - **Voz en Español (ASR)**: `IBM Granite Speech 5.0 2B` (`ibm-granite/granite-speech-5.0-2b`) con fallback nativo del navegador `es-VE`.
   - **Sistema de Diseño UI/UX**: **IBM Carbon Design System v11** (`@carbon/web-components`, *Carbon for AI*, temas `g100`/`g10`) auditado mediante **Carbon MCP** (`https://mcp.carbondesignsystem.com/mcp`) y el skill `carbon-builder`.
2. **Alimentado por el Núcleo `RAG/` de JullBrain**:
   - Conecta directamente con `../JullBrain/RAG` (o `/app/RAG` en Podman) mediante `crates/jullassist-connector`, leyendo `RAG/Informacion_docling_rag/`, `RAG/normativas_chunks/`, `RAG/modelos_ia/` y `RAG/notebooks_db/`.
3. **Ejecución Nativa 100% Rust + Podman Rootless (Windows & Kali Linux)**:
   - Workspace modular `Cargo` (`jullassist-core`, `jullassist-connector`, `jullassist-security`, `jullassist-rag`, `jullassist-agent`, `jullassist-server`) con `#![forbid(unsafe_code)]`, sin archivos Python legados y con subcomando nativo `jullassist healthcheck`.
   - Contenerizado mediante [`Containerfile`](file:///c:/VS%20CODE/CODIGO/JullAssist/Containerfile) de 3 etapas (`builder`, `tester`, `runtime` `UID 1000:GID 0`) y [`podman-compose.yml`](file:///c:/VS%20CODE/CODIGO/JullAssist/podman-compose.yml) endurecido (`userns_mode: keep-id`, `read_only: true`, `cap_drop: [ALL]`, `no-new-privileges:true`, puertos en `127.0.0.1` y cero telemetría).
   - Orquestadores simétricos: [`orquestador_JullAssist.bat`](file:///c:/VS%20CODE/CODIGO/JullAssist/orquestador_JullAssist.bat) (Windows WSL2) y [`orquestador_JullAssist.sh`](file:///c:/VS%20CODE/CODIGO/JullAssist/orquestador_JullAssist.sh) (Kali Linux Rootless).
4. **Pruebas QA 100% Aisladas**:
   - Toda prueba de integración (`cargo test`) debe ejecutarse sobre directorios temporales (`tempfile::TempDir`) sin contaminar `RAG/notebooks_db/` ni `logs/audit_forensic.jsonl`.


