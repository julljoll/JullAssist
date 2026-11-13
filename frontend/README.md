# ⚖️ JullAssist Frontend — Portal Web & Desktop (Astro v5 + Tauri 2.0)

Interfaz de usuario moderna y desacoplada para **JullAssist**, utilizable tanto como **Portal Web** como **Aplicación de Escritorio Nativa para Windows (instalable tipo Figma)**, conectada al motor de alta intensidad cognitiva de **[JullBrain Cloud](https://github.com/julljoll/JullBrain.git)** vía **API REST o MCP (Model Context Protocol)**.

---

## 🎯 ¿Por qué Arquitectura Thin Client con Tauri 2.0?

A diferencia de soluciones pesadas basadas en Electron (que instalan Chromium y Node.js ocupando >300 MB y consumiendo más de 400 MB de RAM), JullAssist Desktop utiliza **Tauri 2.0 + Microsoft Edge WebView2 nativo**:

* **Instalador Ultra-Ligero**: Solo **~10 a 15 MB** (frente a 150-300 MB de Electron).
* **Consumo Mínimo de RAM**: Solo **~30 a 50 MB** de memoria en ejecución.
* **Compatible con Cualquier Computadora**: Corre con total fluidez en laptops o PCs de oficina modestas (Intel Celeron, Core i3, 4 GB de RAM), ya que **toda la carga pesada de IA se procesa en JullBrain Cloud**.
* **Instalador Nativo de un Clic**: Genera ejecutables de instalación estándar de Windows:
  * `.exe` (Instalador NSIS tipo Figma / Slack, no requiere permisos de administrador).
  * `.msi` (Instalador empresarial WiX para despliegue masivo en redes corporativas).

---

## ☁️ Conexión con JullBrain Cloud (REST API & MCP)

La aplicación de escritorio delega la búsqueda híbrida 768d, el razonamiento de IBM Granite 3.3 8B, la verificación Stanford RegLab de Microsoft Phi-4 y los guardrails IBM Granite Guardian a la nube mediante dos vías:

1. **REST API + SSE Streaming**: Comunicación directa de alta velocidad con el backend FastAPI de JullBrain en la nube (`POST /api/v1/query`).
2. **MCP (Model Context Protocol)**: Compatible con el estándar abierto de Anthropic para herramientas y agentes de contexto legal.

> El usuario puede configurar en cualquier momento la **URL del Servidor Cloud** y su **Token / API Key** directamente desde la ventana de Ajustes (`⚙️`) de la aplicación de escritorio.

---

## 🛠️ Comandos de Desarrollo y Compilación

### 1. Desarrollo Web Local (Puerto 4321):
```bash
npm install
npm run dev
```

### 2. Desarrollo Desktop Nativo (Ventana Windows con Hot Reload):
```bash
npm run desktop:dev
```

### 3. Compilar el Instalador para Windows (`.exe` y `.msi`):
```bash
npm run desktop:build
```
> Los instaladores generados se guardan en `src-tauri/target/release/bundle/nsis/` (`JullAssist_1.0.0_x64-setup.exe`) y `bundle/msi/` (`JullAssist_1.0.0_x64_es-ES.msi`).

### 4. Compilación Automática en GitHub Actions:
El repositorio incluye el flujo `.github/workflows/build-windows-installer.yml` que compila automáticamente los instaladores de Windows al crear un tag o ejecutar el workflow manualmente en GitHub.
