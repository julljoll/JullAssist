---
name: carbon-builder
description: >-
  Guía oficial de ingeniería UI/UX con IBM Carbon Design System v11 y Carbon MCP
  para la interfaz Zero-Trust de JullAssist (Harvey AI + Alexa Jurídica).
---

# IBM Carbon Builder — JullAssist v2.0.0

## Reglas Obligatorias de Diseño e Implementación
1. **Consultar siempre Carbon MCP (`carbon-mcp`) cuando esté conectado y autenticado con IBMid:**
   - Usar `docs_search` para verificar patrones de *Carbon v11*, *Carbon for AI* (`cds-ai-label`, explicabilidad) y accesibilidad WCAG 2.1 AA.
   - Usar `code_search` para obtener la sintaxis exacta de `@carbon/web-components` (`cds-header`, `cds-side-nav`, `cds-tile`, `cds-tag`, `cds-inline-notification`, `cds-data-table`, `cds-accordion`, `cds-button`, `cds-toggle`, `cds-select`).
   - Usar `labs_search` / `get_charts` para componentes conversacionales y visualización de métricas del corpus JullBrain.
   - Ejecutar `code_audit` sobre las plantillas HTML/CSS/JS generadas para validar tokens, contraste, tipografía (`IBM Plex Sans`, `IBM Plex Serif`, `IBM Plex Mono`) y IBM 2x Grid.
2. **Tokens y Temas Oficiales (Sin colores arbitrarios):**
   - Tema por defecto: **Carbon `g100`** (`--cds-background: #161616`, `--cds-layer-01: #262626`, `--cds-layer-02: #393939`, `--cds-interactive: #0f62fe`).
   - Tema alternativo de lectura jurídica: **Carbon `g10`** (`--cds-background: #f4f4f4`, `--cds-layer-01: #ffffff`).
   - Semáforo Anti-Alucinación Stanford RegLab mapeado a tokens Carbon Support:
     - Anclado (`VERDE`): `--cds-support-success` (`#24a148` / `#42be65`)
     - Abstención / Histórico (`AMBAR`): `--cds-support-warning` (`#f1c21b`)
     - Bloqueo / Alucinación (`ROJO`): `--cds-support-error` (`#da1e28` / `#fa4d56`)
3. **Cero Dependencias de Runtime Node.js en Producción:**
   - Los activos de Carbon UI se embeben y sirven estáticamente desde `crates/jullassist-server` manteniendo operación 100% offline/air-gapped en Podman Rootless.
