# ⚖️ JullAssist v2.0.0 — Asistente Jurídico RAG 100% IBM en Rust (Harvey + Alexa)

> **Fuente de Datos y Parámetros:** [`https://github.com/julljoll/JullBrain.git`](https://github.com/julljoll/JullBrain.git) (`../JullBrain/RAG`)
> **Modelos IA 100% IBM:** `IBM Granite 3.3 8B Instruct` · `IBM Granite Embedding R2 (768d)` · `IBM Granite Reranker R2` · `IBM Granite Guardian 3.2 (6D)` · `IBM Granite Speech 5.0 2B (ASR Español)`
> **Sistema de Diseño UI/UX:** **IBM Carbon Design System v11** (`https://mcp.carbondesignsystem.com/mcp` + *Carbon for AI*)
> **Entorno de Ejecución:** **100% Rust (`Cargo` Workspace, `#![forbid(unsafe_code)]`)** + **Podman Rootless (Windows 10/11 WSL2 & Kali Linux)**

---

## 1. Arquitectura General: JullBrain ➔ JullAssist Rust (100% IBM)

**JullAssist v2.0.0** es un binario nativo en **Rust** (sin código Python legado ni runtime Node.js) que se ejecuta endurecido en **Podman Rootless** (`userns_mode: keep-id`, `read_only: true`, `cap_drop: [ALL]`, `no-new-privileges:true`, puertos en `127.0.0.1`), ofreciendo:

- **Estudio Harvey:** Análisis jurídico profundo, silogismos, control de vigencia (`VIGENTE` vs `HISTORICO`), expedientes firmados con `SHA-256` y sello `BORRADOR — Res. CNJ n.° 332/2020`.
- **Alexa Jurídica (Voz en Español):** Consultas habladas en español venezolano (`IBM Granite Speech` + Web Speech `es-VE`) con verificación anti-alucinación antes de responder por voz.
- **Healthcheck Nativo en Rust:** Subcomando `jullassist healthcheck` (cero `curl` o `git` en la imagen final).

---

## 2. Estructura del Workspace Rust

```text
JullAssist/
├── Cargo.toml                        Workspace Rust (LTO + Release, edition 2024)
├── Cargo.lock                        Dependencias reproducibles para Podman
├── .gitattributes                    LF para Linux/Kali/Containerfile, CRLF solo para .bat
├── .containerignore                  Contexto ultraligero de build para Podman WSL2/Linux
├── .agents/skills/carbon-builder/    Skill oficial IBM Carbon MCP
├── assistant_config.json             Parámetros 100% IBM sincronizados con JullBrain
├── crates/
│   ├── jullassist-core/              Tipos de dominio, validate_ibm_model() y validación de temperatura [0.0, 0.1]
│   ├── jullassist-connector/         Conector paralelo (rayon) para JullBrain RAG/ (Markdown + DocMeta JSON)
│   ├── jullassist-security/          IBM Granite Guardian 6D, PII Venezuela, citas 1-9.999 y cadena HMAC-SHA256
│   ├── jullassist-rag/               Motor Híbrido (Okapi BM25 ES + Coseno 768d + RRF k=60 + Notebooks SHA-256)
│   ├── jullassist-agent/             Agente Jurídico 100% IBM (Granite 3.3 + Guardian Judge + Granite Speech ASR)
│   └── jullassist-server/            API REST/SSE Axum Zero-Trust + Healthcheck nativo + Portal IBM Carbon
├── Containerfile                     3 etapas: builder (cache capas) | tester (QA) | runtime (UID 1000 / GID 0)
├── podman-compose.yml                Orquestación Rootless endurecida (127.0.0.1:8090 / 127.0.0.1:11434)
├── bootstrap_podman_models.sh        Aprovisionamiento exclusivo de modelos IBM Granite en Podman
├── orquestador_JullAssist.sh         Orquestador Podman Rootless para Kali Linux / Linux
└── orquestador_JullAssist.bat        Orquestador Podman Rootless para Windows 10/11
```

---

## 3. Despliegue en Kali Linux (Podman Rootless)

### Prerrequisitos
```bash
sudo apt update && sudo apt install -y podman podman-compose uidmap passt slirp4netns fuse-overlayfs
sudo usermod --add-subuids 100000-165535 --add-subgids 100000-165535 "$USER"
podman system migrate
```

### Arranque (siempre sin `sudo`)
```bash
chmod +x orquestador_JullAssist.sh bootstrap_podman_models.sh
./orquestador_JullAssist.sh --up       # Construye y levanta en http://127.0.0.1:8090
./orquestador_JullAssist.sh --models   # Descarga modelos 100% IBM Granite en Ollama
./orquestador_JullAssist.sh --test     # Ejecuta cargo test --workspace aislado en Podman
./orquestador_JullAssist.sh --sync     # Sincroniza y sella RAG/modelos_ia con SHA-256
./orquestador_JullAssist.sh --audit    # Verifica integridad HMAC-SHA256
./orquestador_JullAssist.sh --down     # Detiene el enclave
```

---

## 4. Despliegue en Windows 10/11 (Podman Machine WSL2)

### Prerrequisitos
```powershell
winget install RedHat.Podman
podman machine init
podman machine start
```

### Arranque
Ejecuta [`orquestador_JullAssist.bat`](file:///c:/VS%20CODE/CODIGO/JullAssist/orquestador_JullAssist.bat) (arranca automáticamente `podman machine` si está detenida y permite ejecutar la suite QA Rust en Podman sin necesidad de instalar Visual Studio C++ Build Tools en Windows).

---

## 5. Solución Rápida de Problemas
- **Error `subuid` / `subgid` en Kali Linux:** Ejecuta `sudo usermod --add-subuids 100000-165535 --add-subgids 100000-165535 "$USER" && podman system migrate`.
- **Puertos ocupados:** Ajusta `JULLASSIST_PORT` u `OLLAMA_PORT` en tu archivo `.env` (copia de `.env.example`). Por seguridad, `JULLASSIST_BIND_IP` queda fijado en `127.0.0.1`.
- **Modo Air-Gapped / Sin Internet:** Una vez descargados los modelos IBM en `../JullBrain/RAG/modelos_ia/ollama`, el enclave funciona 100% offline con cero telemetría.
