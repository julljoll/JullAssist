# ⚖️ JullAssist v1.0.0 — Asistente Jurídico RAG Dual (IBM Granite + Microsoft Phi-4) en Podman

> **Fuente de Datos y Parámetros:** [`https://github.com/julljoll/JullBrain.git`](https://github.com/julljoll/JullBrain.git) (`../JullBrain/RAG`)  
> **Modelos IA de IBM:** `IBM Granite 3.3 8B Instruct` · `IBM Granite Embedding R2 (768d)` · `IBM Granite Guardian 3.2/3.3 (6D)`  
> **Modelos IA de Microsoft:** `Microsoft Phi-4 (14B / Mini 3.8B)` (Verificador Semántico Cruzado Stanford RegLab & Silogismo Jurídico) · `Microsoft MS-MARCO Cross-Encoder`  
> **Frontend:** **Astro v5** (Portal Web Desacoplado estilo ChatGPT / Claude para Derecho Venezolano)  
> **Entorno de Ejecución:** **Podman Rootless** (`Containerfile` Multi-Stage + `podman-compose.yml`)

---

## 1. Arquitectura General: JullBrain (Preparación) ➔ JullAssist (Ejecución Dual en Podman)

**JullAssist** ejecuta directamente la información estructurada y los parámetros deterministas generados por **[JullBrain](https://github.com/julljoll/JullBrain.git)** dentro de un enclave **Podman Rootless**, combinando los modelos de IA de **IBM** y **Microsoft** con un frontend moderno en **Astro v5**:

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
        ASTRO["🪐 Frontend Astro v5 (Estilo ChatGPT / Claude)<br/>Sidebar + Chat Thread + Citas Chunks + Semáforo Stanford"]
        API["⚡ FastAPI Zero-Trust REST API (app.py :8090)"]
        G6D["🛡️ IBM Granite Guardian 3.2 (6D)<br/>Pre-inferencia: Prompt Injection, HAP y PII Venezolano"]
        HYB["🔍 Motor Híbrido Legal-RAG<br/>BM25 Léxico + Vectores 768d (Granite R2) + RRF (k=60) + Reranker"]
        GEN["🧠 Generador Jurídico Primario<br/>IBM Granite 3.3 8B Instruct (Temp 0.0)"]
        VER["⚖️ Verificador Semántico Cruzado (Stanford RegLab)<br/>Microsoft Phi-4 (Auditoría de Citas [chunk_id] y Silogismo)"]
        SEM["🚦 Semáforo Anti-Alucinación<br/>🟢 ANCLADO | 🟡 DESANCLADO | 🔴 NO_ENCONTRADO"]
        AUD["🔐 Cadena Forense HMAC-SHA256<br/>logs/audit_forensic.jsonl (ISO/IEC 27037)"]
    end

    JB -->|Montaje Volumen :Z / Sincronización| HYB
    PC --> GEN
    PC --> VER
    ASTRO <-->|REST API JSON| API
    API --> G6D
    G6D --> HYB
    HYB --> GEN
    GEN --> VER
    VER --> SEM
    SEM --> AUD
    AUD --> API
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

## 3. Portal Web en Astro v5 (Estilo ChatGPT / Claude)

El frontend de JullAssist ha sido migrado a **Astro v5**, ofreciendo una interfaz gráfica moderna, rápida y desacoplada del motor de IA:

### Componentes de la Interfaz:
1. **Barra Lateral Retráctil (`Sidebar.astro`)**:
   - **Nueva Consulta**: Botón rápido con atajo de teclado (`Ctrl + N`).
   - **Expedientes Criptográficos**: Selección de cuadernos jurídicos sellados con SHA-256 (`RAG/notebooks_db`).
   - **Filtro Dinámico de Materias**: Poblado automáticamente desde el inventario de JullBrain (Penal, Civil, Laboral, Constitucional, etc.).
   - **Telemetría JullBrain**: Indicador en vivo de estado del corpus, fragmentos activos en memoria, total de documentos Docling y botón para recarga en caliente (`/api/v1/jullbrain/reload`).
2. **Barra Superior de Control (`TopBar.astro`)**:
   - Selector de orquestación dual (`IBM Granite 3.3` + `Microsoft Phi-4`).
   - **Semáforo Stanford RegLab Dinámico**: Visualización de anclaje (`🟢 ANCLADO`, `🟡 DESANCLADO`, `🔴 NO_ENCONTRADO`).
   - Trazabilidad y acceso a la cadena de custodia HMAC-SHA256 (`/api/v1/security/audit`).
3. **Área Conversacional y Tarjetas de Evidencia (`index.astro`, `WelcomeHero.astro`)**:
   - **Estado Inicial**: Tarjetas con consultas sobre legislación venezolana real (Ética del abogado, Ley de Tierras, LOTTT, Tutela judicial Art. 49).
   - **Burbujas de Respuesta**: Renderizado de Markdown legal, sello de agua condicional de borrador (`Res. CNJ 332/2020`), tarjeta de auditoría Stanford RegLab y cajón interactivo de evidencias documentales (`[chunk_id]`, artículo, gaceta oficial, página, score de reranking y fragmento literal).
4. **Barra de Entrada Flotante**:
   - Textarea auto-ajustable con atajo `Enter` para enviar y `Shift + Enter` para salto de línea.
   - Chips informativos de materia activa, orquestación y temperatura fija (`0.0`).

---

## 4. Estructura del Proyecto

```text
JullAssist/
├── frontend/                      Portal Web Jurídico en Astro v5 (Estilo ChatGPT / Claude)
│   ├── src/
│   │   ├── components/            Componentes Astro: Sidebar, TopBar, WelcomeHero, SettingsModal
│   │   ├── lib/                   Cliente API (api.ts) y definiciones TypeScript (types.ts)
│   │   ├── pages/index.astro      Página principal reactiva con streaming de estado y citas
│   │   └── styles/global.css      Sistema de diseño legal executive dark mode
│   ├── astro.config.mjs           Configuración de Astro v5 y Proxy de Vite hacia FastAPI
│   └── package.json               Dependencias y scripts de Astro
├── assistant_config.json          Parámetros sincronizados con JullBrain/pipeline_config.json + Dual IBM/Microsoft
├── jullbrain_connector.py         Conector nativo que lee RAG/Informacion_docling_rag y RAG/normativas_chunks
├── hybrid_rag_engine.py           Motor Híbrido (Okapi BM25 + Vectores 768d Granite R2 + RRF + Reranker + Notebooks SHA-256)
├── dual_ai_engine.py              Orquestador Dual (IBM Granite 3.3 + Microsoft Phi-4 + Semáforo Stanford RegLab)
├── security_forensic.py           Guardrails 6D (IBM Granite Guardian) + Cadena de Custodia HMAC-SHA256
├── app.py                         API REST Zero-Trust (FastAPI) + Servidor Astro v5 Compilado (Puerto 8090)
├── sync_jullbrain.py              Sincronizador y sellador SHA-256 del corpus de JullBrain
├── Containerfile                  Multi-stage build (Astro Builder en Node.js + Runtime Podman Rootless Python 3.12)
├── podman-compose.yml             Orquestación Podman multicontenedor (jullassist-core + jullassist-ollama)
├── bootstrap_podman_models.sh     Aprovisionamiento de modelos IBM Granite y Microsoft Phi-4 en Podman
├── orquestador_JullAssist.bat     Iniciador maestro con Encabezado Canónico oficial
└── tests/
    └── test_jullassist.py         Suite de pruebas unitarias, forenses y anti-alucinación
```

---

## 5. Modos de Ejecución

### Modo A: Desarrollo Local con Hot Reloading
Para trabajar en la interfaz de Astro con recarga en caliente mientras FastAPI corre en segundo plano:

```bash
# Terminal 1: Backend FastAPI
python3 app.py

# Terminal 2: Frontend Astro v5
cd frontend
npm install
npm run dev
```
> El portal web estará disponible en `http://localhost:4321` y las llamadas a `/api/*` se redirigen automáticamente a `http://localhost:8090`.

### Modo B: Despliegue Unificado en Podman Rootless (Recomendado)
El `Containerfile` utiliza un **Multi-Stage Build** que compila la aplicación Astro en Node.js y copia los artefactos estáticos a la imagen de ejecución en Python:

```bash
# 1. Construir y levantar los contenedores en Podman
podman compose -f podman-compose.yml up -d --build

# 2. Aprovisionar los modelos de IA en la bóveda de Ollama
bash bootstrap_podman_models.sh

# 3. Acceder al Portal Web Jurídico en:
# http://localhost:8090
```

---

## 6. Endpoints de la API REST Zero-Trust

| Endpoint | Método | Descripción |
| :--- | :---: | :--- |
| `GET /` | `GET` | Sirve la interfaz web compilada de Astro v5 (o estado JSON si se solicita `application/json`). |
| `GET /health` | `GET` | Estado del enclave Podman, inventario del corpus JullBrain y modelos IA. |
| `GET /api/v1/jullbrain/status` | `GET` | Inventario detallado de normativas Markdown Docling y chunks jerárquicos. |
| `POST /api/v1/jullbrain/reload` | `POST` | Reindexación en caliente del corpus de JullBrain en memoria. |
| `POST /api/v1/query` | `POST` | Consulta jurídica con Guardrail 6D, búsqueda híbrida 768d y juez Stanford RegLab. |
| `GET /api/v1/notebooks` | `GET` | Listado de expedientes forenses firmados con SHA-256. |
| `POST /api/v1/notebooks` | `POST` | Creación de expediente jurídico aislado con verificación criptográfica. |
| `GET /api/v1/security/audit` | `GET` | Trazabilidad y cadena de custodia HMAC-SHA256 (ISO/IEC 27037). |
| `GET /api/v1/security/vault` | `GET` | Manifiesto criptográfico SHA-256 de la bóveda local de modelos IA. |

---

## 7. Ejecución de Pruebas Unitarias

Para validar la integridad de la búsqueda híbrida, verificación Stanford RegLab, guardrails de PII venezolano y la cadena de custodia forense:

```bash
python3 -m unittest discover tests
```
*7 pruebas unitarias y de integración ejecutadas: **100% OK**.*

---

## 8. Aplicación de Escritorio para Windows (Instalación Tipo Figma)

Para permitir que **JullAssist** se instale en **cualquier computadora Windows de cualquier estándar** (desde laptops con Celeron o 4 GB de RAM hasta estaciones de trabajo) sin requerir GPU local ni ejecutar contenedores pesados en la máquina del cliente, se utiliza una arquitectura **Thin Client con Tauri 2.0**:

```mermaid
flowchart LR
    subgraph PC["💻 Cualquier PC Windows (Cliente Ligero ~15 MB / 40 MB RAM)"]
        APP["⚖️ JullAssist Desktop (.exe / .msi)<br/>Tauri 2.0 + WebView2 Nativo + Astro v5"]
        CONF["⚙️ Configuración de Conexión<br/>URL Cloud + Token + Modo REST / MCP"]
    end

    subgraph CLOUD["☁️ JullBrain Cloud / VPS (Alta Carga de IA & GPUs)"]
        direction TB
        GATEWAY["🛡️ Gateway Seguro HTTPS / WSS / MCP"]
        PODMAN["🦭 Enclave Podman / vLLM / Ollama<br/>IBM Granite 3.3 8B + Microsoft Phi-4 + Guardian 6D"]
        RAG["📦 Corpus Forense JullBrain RAG/<br/>124 Normativas Docling + 768d Chunks"]
    end

    APP <-->|REST API / SSE Streaming| GATEWAY
    APP <-->|MCP Protocol (Model Context Protocol)| GATEWAY
    GATEWAY --> PODMAN
    PODMAN --> RAG
```

### Ventajas frente a Electron:
* **Instalador de ~10 a 15 MB** (frente a los más de 150-300 MB de Electron).
* **Consumo de ~30 a 50 MB de memoria RAM** (frente a 400-600 MB de Chromium).
* **Instalador NSIS (`.exe`) de un solo clic**: Se instala en el perfil de usuario sin requerir permisos de administrador (igual que Figma, Slack o VS Code).
* **Paquete MSI (`.msi`)**: Para despliegue centralizado mediante GPO o Microsoft Intune en despachos o tribunales.

### Cómo compilar el instalador para Windows:
```bash
cd frontend
npm install
npm run desktop:build
```
> Los instaladores listos para distribuir se generan en `frontend/src-tauri/target/release/bundle/nsis/JullAssist_1.0.0_x64-setup.exe` y `bundle/msi/JullAssist_1.0.0_x64_es-ES.msi`.

### Automatización en la Nube con GitHub Actions:
El repositorio cuenta con el flujo automatizado [`.github/workflows/build-windows-installer.yml`](file:///.github/workflows/build-windows-installer.yml) que compila nativamente en un runner `windows-latest` de GitHub y genera los instaladores descargables con cada versión o lanzamiento.

