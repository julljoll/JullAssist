# 🧠 Instrucciones Maestras para Google Antigravity — JullAssist v1.0.0

Este repositorio contiene **JullAssist**, el Asistente Jurídico RAG ejecutado en **Podman** que consume el núcleo documental y los parámetros de [`JullBrain`](https://github.com/julljoll/JullBrain.git).

## Reglas Arquitectónicas Esenciales
1. **Arquitectura Dual de IA (IBM + Microsoft)**:
   - **IBM**: `IBM Granite 3.3 8B Instruct` (Generador Jurídico, `temperature=0.0`), `IBM Granite Embedding R2` (`768` dims), `IBM Granite Guardian 3.2 5B` (Guardrail Cognitivo 6D).
   - **Microsoft**: `Microsoft Phi-4` (`microsoft/phi-4` / `phi4:14b` / `phi4-mini:3.8b`) como Verificador Semántico Cruzado independiente bajo el protocolo **Stanford RegLab** (Skill 08 de JullBrain: `ANCLADO` 🟢, `DESANCLADO` 🟡, `NO_ENCONTRADO` 🔴) y analizador de silogismo jurídico.
2. **Alimentado por el Núcleo `RAG/` de JullBrain**:
   - Conecta directamente con `../JullBrain/RAG` (o `/app/RAG` en Podman) mediante [`jullbrain_connector.py`](file:///c:/VS%20CODE/CODIGO/JullAssist/jullbrain_connector.py), leyendo `RAG/Informacion_docling_rag/`, `RAG/normativas_chunks/`, `RAG/modelos_ia/` y `RAG/notebooks_db/`.
3. **Ejecución Nativa en Podman Rootless**:
   - Contenerizado mediante [`Containerfile`](file:///c:/VS%20CODE/CODIGO/JullAssist/Containerfile) y [`podman-compose.yml`](file:///c:/VS%20CODE/CODIGO/JullAssist/podman-compose.yml) con `--security-opt=no-new-privileges:true` y cero telemetría (`HF_HUB_DISABLE_TELEMETRY=1`, `DO_NOT_TRACK=1`).

