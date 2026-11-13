# ⚖️ JullAssist Frontend — Portal Web Jurídico en Astro v5 (Estilo ChatGPT / Claude)

Interfaz de usuario moderna y desacoplada para **JullAssist**, inspirada en los portales líderes de Inteligencia Artificial (ChatGPT, Claude, AI Studio), conectada vía API REST con el motor de IA y el núcleo documental de **[JullBrain](https://github.com/julljoll/JullBrain.git)**.

---

## 🎯 Características Principales

1. **Diseño Estilo ChatGPT / Claude**:
   - **Barra lateral retráctil**: Historial de expedientes criptográficos (Notebooks SHA-256), filtro dinámico por materias jurídicas (Penal, Civil, Laboral, etc.), telemetría en tiempo real del corpus de JullBrain y botón de recarga en caliente.
   - **Barra superior de control**: Selector de modelo dual (`IBM Granite 3.3 8B` + `Microsoft Phi-4`), semáforo anti-alucinación dinámico Stanford RegLab (`ANCLADO` 🟢, `DESANCLADO` 🟡, `NO_ENCONTRADO` 🔴), y acceso directo a la cadena forense HMAC-SHA256.
   - **Área de conversación fluida**: Burbujas de mensaje con formato Markdown legal, sello de agua condicional de borrador (`Res. CNJ 332/2020`), cajón expandible de evidencias documentales (`[chunk_id]`, artículo, gaceta oficial, score de reranking y fragmento literal).
   - **Barra de entrada flotante**: Textarea con auto-ajuste de altura, atajo de teclado (`Enter` para enviar, `Shift+Enter` para salto de línea), chips de parámetros activos (materia, orquestación, temperatura `0.0`) y pie de página de cumplimiento.

2. **Conexión Directa con JullBrain API**:
   - `POST /api/v1/query`: Consulta jurídica con búsqueda híbrida (BM25 + Dense Knn 768d IBM Granite R2 + Reranker MS-MARCO).
   - `GET /api/v1/jullbrain/status`: Monitoreo del inventario de normativas Markdown Docling y Chunks jerárquicos.
   - `POST /api/v1/jullbrain/reload`: Reindexación en caliente del corpus documental.
   - `GET /api/v1/notebooks`: Gestión de expedientes forenses.
   - `GET /api/v1/security/audit`: Trazabilidad y cadena de custodia forense ISO/IEC 27037.

---

## 🚀 Estructura del Frontend

```text
frontend/
├── src/
│   ├── components/
│   │   ├── Sidebar.astro         # Menú lateral, expedientes y telemetría de JullBrain
│   │   ├── TopBar.astro          # Selector de IA, semáforo Stanford RegLab y acciones
│   │   ├── WelcomeHero.astro     # Estado de bienvenida con sugerencias de leyes venezolanas
│   │   └── SettingsModal.astro   # Modal de modos de orquestación, PII y borrador
│   ├── lib/
│   │   ├── api.ts                # Cliente HTTP para endpoints de JullAssist / JullBrain
│   │   └── types.ts              # Definiciones TypeScript de modelos, citas y respuestas
│   ├── styles/
│   │   └── global.css            # Sistema de diseño ejecutivo jurídico (Dark Theme)
│   └── pages/
│       └── index.astro           # Página principal reactiva del portal
├── public/                       # Favicones e iconos
├── astro.config.mjs              # Configuración de Astro v5 y Proxy de Vite hacia FastAPI
└── package.json                  # Dependencias y scripts
```

---

## 🛠️ Comandos de Ejecución

### Modo Desarrollo (Hot Reloading en puerto 4321):
```bash
cd frontend
npm install
npm run dev
```
> El servidor Vite redirige automáticamente las llamadas a `/api/*` hacia `http://localhost:8090` (FastAPI).

### Compilación Estática para Producción:
```bash
cd frontend
npm run build
```
> Genera los archivos optimizados en `frontend/dist/`. FastAPI en `app.py` sirve automáticamente este build en la raíz `http://localhost:8090`.

### Despliegue en Podman Rootless:
El `Containerfile` del proyecto incluye un multi-stage build que compila automáticamente la aplicación Astro en Node.js y la copia al runtime de Python.
```bash
podman compose up -d --build
```
