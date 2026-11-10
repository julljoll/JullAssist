# ⚖️ JullAssist v1.0.0 — Asistente Jurídico RAG Dual (IBM Granite + Microsoft Phi-4) en Podman

> **Fuente de Datos y Parámetros:** [`https://github.com/julljoll/JullBrain.git`](https://github.com/julljoll/JullBrain.git) (`../JullBrain/RAG`)
> **Modelos IA de IBM:** `IBM Granite 3.3 8B Instruct` · `IBM Granite Embedding R2 (768d)` · `IBM Granite Guardian 3.2/3.3 (6D)`
> **Modelos IA de Microsoft:** `Microsoft Phi-4 (14B / Mini 3.8B)` (Verificador Semántico Cruzado Stanford RegLab & Silogismo Jurídico) · `Microsoft MS-MARCO Cross-Encoder`
> **Entorno de Ejecución Nativo:** **Podman Rootless** (`Containerfile` + `podman-compose.yml`)

---

## 1. Arquitectura General: JullBrain (Preparación) ➔ JullAssist (Ejecución Dual en Podman)

**JullAssist** está diseñado para ejecutar directamente la información estructurada y los parámetros deterministas generados por **[JullBrain](https://github.com/julljoll/JullBrain.git)** dentro de un enclave **Podman Rootless**, combinando lo mejor de los modelos de IA de **IBM** y **Microsoft**:

```mermaid
flowchart TD
    subgraph JB["📦 Núcleo JullBrain (https://github.com/julljoll/JullBrain.git)"]
        DB["RAG/Informacion_docling_rag/<br/>(124 Normativas Markdown + YAML Frontmatter)"]
        CH["RAG/normativas_chunks/<br/>(97 Archivos hierarchical_chunks.json)"]
        MV["RAG/modelos_ia/<br/>(Bóveda Criptográfica Local SHA-256)"]
        NB["RAG/notebooks_db/<br/>(Expedientes Firmados SHA-256)"]
        PC["pipeline_config.json<br/>(Temp=0.0, Top_P=0.05, Top_K=20, Seed=42)"]
    end

    subgraph PODMAN["🦭 Enclave Podman Rootless (jullassist_enclave)"]
        direction TB
        G6D["🛡️ IBM Granite Guardian 3.2 (6D)<br/>Pre-inferencia: Prompt Injection, HAP y PII Venezolano"]
        HYB["🔍 Motor Híbrido Legal-RAG<br/>BM25 Léxico + Vectores 768d (IBM Granite R2) + RRF (k=60) + Reranker"]
        GEN["🧠 Generador Jurídico Primario<br/>IBM Granite 3.3 8B Instruct (Temp 0.0)"]
        VER["⚖️ Verificador Semántico Cruzado (Stanford RegLab)<br/>Microsoft Phi-4 (Auditoría de Citas [chunk_id] y Silogismo)"]
        SEM["🚦 Semáforo Anti-Alucinación<br/>🟢 ANCLADO | 🟡 DESANCLADO | 🔴 NO_ENCONTRADO"]
        AUD["🔐 Cadena Forense HMAC-SHA256<br/>logs/audit_forensic.jsonl (ISO/IEC 27037)"]
    end

    JB -->|Montaje Volumen :Z / Sincronización| HYB
    PC --> GEN
    PC --> VER
    G6D --> HYB
    HYB --> GEN
    GEN --> VER
    VER --> SEM
    SEM --> AUD
```

---

## 2. División de Roles entre Modelos de IA de IBM y Microsoft

Siguiendo la directriz de la **Fase 08 (Mitigación de Alucinación Stanford RegLab)** de `JullBrain` (*"Nunca se usa el mismo turno o modelo de generación para autoverificarse"*), **JullAssist** reparte las responsabilidades cognitivas entre **IBM** y **Microsoft**:

| Componente | Proveedor | Modelo IA | Función en JullAssist | Parámetros (`JullBrain`) |
| :--- | :---: | :--- | :--- | :--- |
| **Guardrail Cognitivo 6D** | **IBM** | `ibm-granite/granite-guardian-3.2-5b` (`granite3.2-guardian:5b`) | Filtrado pre-inferencia (Prompt Injection, HAP, Cédula/RIF venezolano) y post-inferencia. | `threshold = 0.85` |
| **Embeddings Semánticos** | **IBM** | `ibm-granite/granite-embedding-311m-multilingual-r2` | Vectorización semántica de `768` dimensiones sobre `normativas_chunks`. | `dim = 768`, `batch = 32`, `trust_remote_code = False` |
| **Generador Jurídico Primario** | **IBM** | `ibm-granite/granite-3.3-8b-instruct-GGUF` (`granite3.3:8b`) | Síntesis normativa determinista con citación obligatoria `[chunk_id]` y abstención explícita. | `temp = 0.0`, `top_p = 0.05`, `top_k = 20`, `seed = 42`, `ctx = 128000` |
| **Verificador Cruzado & Silogismo** | **Microsoft** | `microsoft/phi-4` (`phi4:14b` / `phi4-mini:3.8b`) | Juez independiente Stanford RegLab (`RESPALDADO` / `NO_RESPALDADO`), detección de derogatorias/antinomias y silogismo jurídico. | `temp = 0.0`, `seed = 42`, `ctx = 16384` |
| **Reranker Léxico-Semántico** | **Microsoft** | `cross-encoder/ms-marco-MiniLM-L-6-v2` | Reordenamiento de precisión tras la Fusión Recíproca de Rangos (`RRF k=60`). | `top_k_candidates = 20`, `top_k_context = 5` |

---

## 3. Estructura del Proyecto

```text
JullAssist/
├── assistant_config.json          Parámetros sincronizados con JullBrain/pipeline_config.json + Dual IBM/Microsoft
├── jullbrain_connector.py         Conector nativo que lee RAG/Informacion_docling_rag y RAG/normativas_chunks
├── hybrid_rag_engine.py           Motor Híbrido (Okapi BM25 + Vectores 768d Granite R2 + RRF + Reranker + Notebooks SHA-256)
├── dual_ai_engine.py              Orquestador Dual (IBM Granite 3.3 + Microsoft Phi-4 + Semáforo Stanford RegLab)
├── security_forensic.py           Guardrails 6D (IBM Granite Guardian) + Cadena de Custodia HMAC-SHA256
├── app.py                         API REST Zero-Trust (FastAPI) + Portal Web Jurídico HTML5/CSS3 (Puerto 8090)
├── sync_jullbrain.py              Sincronizador y sellador SHA-256 del corpus de JullBrain
├── Containerfile                  Imagen Podman Rootless (--userns=keep-id, --security-opt=no-new-privileges)
├── podman-compose.yml             Orquestación Podman multicontenedor (jullassist-core + jullassist-ollama)
├── bootstrap_podman_models.sh     Aprovisionamiento de modelos IBM Granite y Microsoft Phi-4 en Podman
├── orquestador_JullAssist.bat     Iniciador maestro con Encabezado Canónico oficial
└── tests/
    └── test_jullassist.py         Suite de pruebas unitarias, forenses y anti-alucinación
```

---

## 4. Despliegue y Ejecución dentro de Podman

### Paso 1: Construir y levantar el enclave en Podman
```bash
# Construir imagen rootless de JullAssist
podman build -f Containerfile -t localhost/jullassist-dual-rag:1.0.0 .

# Levantar jullassist-core (puerto 8090) + jullassist-ollama (puerto 11434)
# Monta automáticamente ../JullBrain/RAG en /app/RAG:Z
podman compose -f podman-compose.yml up -d
```

### Paso 2: Aprovisionar los modelos de IA de IBM y Microsoft en la bóveda de Podman
```bash
bash bootstrap_podman_models.sh
# O individualmente:
podman exec jullassist-ollama ollama pull granite3.3:8b
podman exec jullassist-ollama ollama pull granite3.2-guardian:5b
podman exec jullassist-ollama ollama pull granite-embedding:278m
podman exec jullassist-ollama ollama pull phi4:14b
```

### Paso 3: Acceder al Asistente Jurídico
- **Portal Web Jurídico Zero-Trust:** `http://localhost:8090`
- **Estado del Corpus JullBrain:** `GET http://localhost:8090/api/v1/jullbrain/status`
- **Consulta Jurídica Dual (IBM + Microsoft):** `POST http://localhost:8090/api/v1/query`
- **Auditoría Forense HMAC-SHA256:** `GET http://localhost:8090/api/v1/security/audit`
