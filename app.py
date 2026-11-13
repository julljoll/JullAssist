"""
app.py — Portal Web Zero-Trust & API REST de JullAssist (Asistente Jurídico RAG Dual IBM + Microsoft)
Ejecutado nativamente dentro de Podman Rootless y alimentado por el núcleo RAG/ de JullBrain:
https://github.com/julljoll/JullBrain.git

Modelos IA Integrados:
  - IBM Granite 3.3 8B Instruct (Generación Jurídica Determinista, Temp 0.0)
  - IBM Granite Embedding R2 768d (Vectores Semánticos Multilingües)
  - IBM Granite Guardian 3.2 5B (Guardrail Cognitivo 6D: Inyección, HAP, PII Venezolano)
  - Microsoft Phi-4 14B / Mini (Verificador Semántico Cruzado Stanford RegLab & Silogismo Jurídico)
"""

from __future__ import annotations

import logging
import os
from pathlib import Path
from typing import Any, Dict, List, Optional

from fastapi import FastAPI, HTTPException, Header, Request, status
from fastapi.middleware.cors import CORSMiddleware
from fastapi.responses import HTMLResponse
from fastapi.staticfiles import StaticFiles
from pydantic import BaseModel, Field

BASE_DIR = Path(__file__).resolve().parent
FRONTEND_DIST = BASE_DIR / "frontend" / "dist"

from dual_ai_engine import default_dual_ai_engine
from hybrid_rag_engine import (
    NotebookIntegrityError,
    default_hybrid_rag_engine,
    default_notebook_manager,
)
from jullbrain_connector import default_jullbrain_connector
from security_forensic import default_audit_logger, seal_and_verify_model_vault
from version import __jullbrain_compat__, __version__

logging.basicConfig(level=logging.INFO, format="%(asctime)s [%(levelname)s] %(name)s: %(message)s")
logger = logging.getLogger("JullAssist.API")

app = FastAPI(
    title="JullAssist — Asistente Jurídico RAG Dual (IBM Granite + Microsoft Phi-4)",
    description=(
        "Asistente Jurídico Forense ejecutado en Podman Rootless, alimentado por el núcleo "
        "RAG/ y los parámetros deterministas de https://github.com/julljoll/JullBrain.git"
    ),
    version=__version__,
)

app.add_middleware(
    CORSMiddleware,
    allow_origins=[
        "http://127.0.0.1:8090",
        "http://localhost:8090",
        "http://127.0.0.1:4321",
        "http://localhost:4321",
        "http://127.0.0.1:3000",
        "http://localhost:3000",
        "http://127.0.0.1:8080",
        "http://localhost:8080",
    ],
    allow_credentials=True,
    allow_methods=["GET", "POST", "DELETE", "OPTIONS"],
    allow_headers=["*"],
)


@app.middleware("http")
async def zero_trust_security_headers_middleware(request: Request, call_next):
    """Inyecta cabeceras de endurecimiento de seguridad HTTP (Zero-Trust IBM/Microsoft)."""
    response = await call_next(request)
    response.headers["X-Content-Type-Options"] = "nosniff"
    response.headers["X-Frame-Options"] = "DENY"
    response.headers["Referrer-Policy"] = "no-referrer"
    response.headers["X-Permitted-Cross-Domain-Policies"] = "none"
    response.headers["Cache-Control"] = "no-store"
    return response


# ─── ESQUEMAS PYDANTIC ───

class LegalQueryRequest(BaseModel):
    query: str = Field(..., description="Consulta jurídica o normativa en lenguaje natural")
    category_filter: Optional[str] = Field(None, description="Categoría de JullBrain (Penal, Civil, Constitucion, etc.)")
    orchestration_mode: str = Field(
        "ibm_gen_ms_verifier",
        description="Modo Dual: ibm_gen_ms_verifier | ms_gen_ibm_guardian | dual_consensus_ibm_ms",
    )
    top_k: int = Field(20, description="Candidatos a recuperar (parámetro top_k de JullBrain)")
    is_draft_decision: bool = Field(False, description="Si es True, estampa sello obligatorio de BORRADOR humano")
    redact_pii: bool = Field(False, description="Si es True, redacta Cédula/RIF/Teléfono/Email antes de inferir")
    user_id: str = Field("operador_juridico", description="ID del operador jurídico")
    notebook_id: str = Field("corpus_jullbrain", description="ID del expediente o corpus")


class NotebookCreateRequest(BaseModel):
    name: str = Field(..., description="Nombre del expediente jurídico")
    description: str = Field("", description="Descripción del caso o materia")
    user_id: str = Field("operador_juridico", description="ID del usuario creador")


# ─── ENDPOINTS DE ESTADO, CORPUS JULLBRAIN Y AUDITORÍA ───

@app.get("/health")
def health_check():
    """Salud del contenedor Podman, estado del corpus JullBrain y motores IA IBM + Microsoft."""
    inventory = default_jullbrain_connector.scan_corpus_inventory()
    params = default_jullbrain_connector.get_effective_parameters()
    chain_status = default_audit_logger.verify_log_integrity()

    return {
        "status": "healthy",
        "system": "JullAssist Legal-RAG (Podman Enclave)",
        "version": __version__,
        "jullbrain_compatibility": __jullbrain_compat__,
        "runtime": os.environ.get("JULLASSIST_ENV", "podman"),
        "jullbrain_corpus": inventory,
        "models_configured": {
            "ibm": params["ibm_models"],
            "microsoft": params["microsoft_models"],
        },
        "audit_chain_status": chain_status["status"],
    }


@app.get("/api/v1/jullbrain/status")
def get_jullbrain_status():
    """Retorna el inventario detallado de RAG/ preparado por JullBrain y los parámetros activos."""
    inventory = default_jullbrain_connector.scan_corpus_inventory()
    chunks_loaded = default_hybrid_rag_engine.ensure_corpus_loaded()
    params = default_jullbrain_connector.get_effective_parameters()
    ollama_status = default_dual_ai_engine.check_ollama_models_status()

    return {
        "status": "connected" if inventory["connected"] else "standby",
        "upstream_repository": "https://github.com/julljoll/JullBrain.git",
        "active_chunks_indexed": chunks_loaded,
        "inventory": inventory,
        "effective_parameters": params,
        "ollama_runtime": ollama_status,
    }


@app.post("/api/v1/jullbrain/reload")
def reload_jullbrain_corpus():
    """Fuerza la recarga e indexación en caliente del directorio RAG/ de JullBrain."""
    count = default_hybrid_rag_engine.ensure_corpus_loaded(force_reload=True)
    default_audit_logger.log_event(
        event_type="RELOAD_JULLBRAIN_CORPUS",
        action_details={"chunks_indexed": count, "rag_dir": str(default_jullbrain_connector.rag_dir)},
    )
    return {
        "status": "reloaded",
        "chunks_indexed": count,
        "rag_dir": str(default_jullbrain_connector.rag_dir),
    }


@app.post("/api/v1/query")
def execute_legal_query(req: LegalQueryRequest):
    """
    Endpoint principal del Asistente Jurídico Dual (IBM Granite 3.3 + Microsoft Phi-4)
    con parámetros de JullBrain y verificación anti-alucinación Stanford RegLab.
    """
    return default_dual_ai_engine.execute_legal_rag_query(
        query=req.query,
        category_filter=req.category_filter,
        orchestration_mode=req.orchestration_mode,
        top_k=req.top_k,
        is_draft_decision=req.is_draft_decision,
        redact_pii=req.redact_pii,
        user_id=req.user_id,
        notebook_id=req.notebook_id,
    )


@app.post("/api/v1/notebooks", status_code=status.HTTP_201_CREATED)
def create_notebook(req: NotebookCreateRequest):
    """Crea un expediente jurídico aislado con firma criptográfica SHA-256."""
    nb = default_notebook_manager.create_notebook(
        name=req.name,
        description=req.description,
        user_id=req.user_id,
    )
    return {"status": "created", "notebook": nb}


@app.get("/api/v1/notebooks")
def list_notebooks(user_id: Optional[str] = None):
    """Lista los expedientes jurídicos en RAG/notebooks_db."""
    return {"notebooks": default_notebook_manager.list_notebooks(user_id=user_id)}


@app.get("/api/v1/notebooks/{notebook_id}")
def get_notebook(notebook_id: str, user_id: str = "operador_juridico"):
    """Verifica el hash SHA-256 y carga un expediente jurídico."""
    try:
        nb = default_notebook_manager.verify_and_load_notebook(notebook_id, user_id=user_id)
        return {"status": "verified", "notebook": nb}
    except NotebookIntegrityError as e:
        raise HTTPException(status_code=403, detail=str(e))
    except FileNotFoundError as e:
        raise HTTPException(status_code=404, detail=str(e))


@app.get("/api/v1/security/audit")
def get_forensic_audit_trail(limit: int = 30):
    """Retorna la cadena de custodia HMAC-SHA256 y verifica su integridad."""
    integrity = default_audit_logger.verify_log_integrity()
    events = default_audit_logger.get_recent_events(limit=limit)
    return {
        "chain_integrity": integrity,
        "events": events,
    }


@app.get("/api/v1/security/vault")
def inspect_model_vault():
    """Audita el manifiesto SHA-256 de la bóveda local RAG/modelos_ia."""
    return seal_and_verify_model_vault(default_jullbrain_connector.modelos_ia_dir)


# ─── INTERFAZ WEB NATIVA ZERO-TRUST (ASTRO v5 — ESTILO CHATGPT) ───

if (FRONTEND_DIST / "_astro").exists():
    app.mount("/_astro", StaticFiles(directory=str(FRONTEND_DIST / "_astro")), name="astro_assets")


@app.get("/")
def serve_portal(accept: Optional[str] = Header(None)):
    if accept and "application/json" in accept and "text/html" not in accept:
        return {
            "status": "online",
            "system": "JullAssist — Asistente Jurídico RAG Dual (IBM + Microsoft)",
            "version": __version__,
            "upstream": "https://github.com/julljoll/JullBrain.git",
            "runtime": "Podman Rootless Enclave",
            "frontend": "Astro v5 (ChatGPT Style)",
        }
    dist_index = FRONTEND_DIST / "index.html"
    if dist_index.exists():
        return HTMLResponse(dist_index.read_text(encoding="utf-8"))
    return HTMLResponse(PORTAL_HTML)


PORTAL_HTML = """<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>JullAssist v1.0 — Asistente Jurídico RAG Dual (IBM Granite + Microsoft Phi-4)</title>
  <style>
    :root {
      --bg-main: #0b0f17;
      --bg-panel: #131b2e;
      --bg-card: #1a243b;
      --border: #2a395c;
      --ibm-blue: #0f62fe;
      --ms-teal: #00a4ef;
      --text-main: #f0f4f8;
      --text-muted: #9fb3c8;
      --green: #24a148;
      --amber: #f1c21b;
      --red: #da1e28;
    }
    * { box-sizing: border-box; margin: 0; padding: 0; }
    body {
      background: var(--bg-main);
      color: var(--text-main);
      font-family: 'Segoe UI', system-ui, -apple-system, sans-serif;
      line-height: 1.5;
      padding: 1.25rem;
    }
    .header {
      display: flex;
      flex-wrap: wrap;
      justify-content: space-between;
      align-items: center;
      background: linear-gradient(90deg, #0d1627 0%, #162447 100%);
      border: 1px solid var(--border);
      border-radius: 10px;
      padding: 1rem 1.5rem;
      margin-bottom: 1.25rem;
    }
    .header h1 { font-size: 1.35rem; font-weight: 700; letter-spacing: 0.3px; }
    .badges { display: flex; gap: 0.5rem; flex-wrap: wrap; margin-top: 0.4rem; }
    .badge {
      font-size: 0.75rem;
      padding: 0.25rem 0.65rem;
      border-radius: 999px;
      font-weight: 600;
      border: 1px solid rgba(255,255,255,0.15);
    }
    .badge-ibm { background: rgba(15, 98, 254, 0.25); color: #78a9ff; border-color: var(--ibm-blue); }
    .badge-ms { background: rgba(0, 164, 239, 0.22); color: #82dffe; border-color: var(--ms-teal); }
    .badge-podman { background: rgba(138, 63, 252, 0.22); color: #d4bbff; border-color: #8a3ffc; }
    .grid {
      display: grid;
      grid-template-columns: 340px 1fr;
      gap: 1.25rem;
    }
    @media (max-width: 960px) { .grid { grid-template-columns: 1fr; } }
    .panel {
      background: var(--bg-panel);
      border: 1px solid var(--border);
      border-radius: 10px;
      padding: 1.2rem;
    }
    .panel h2 {
      font-size: 1rem;
      margin-bottom: 0.85rem;
      color: #82cfff;
      border-bottom: 1px solid var(--border);
      padding-bottom: 0.45rem;
    }
    .stat-row {
      display: flex;
      justify-content: space-between;
      font-size: 0.85rem;
      padding: 0.35rem 0;
      border-bottom: 1px dashed rgba(255,255,255,0.07);
    }
    label { display: block; font-size: 0.82rem; color: var(--text-muted); margin: 0.75rem 0 0.3rem; }
    select, textarea, input[type="text"] {
      width: 100%;
      background: var(--bg-card);
      color: var(--text-main);
      border: 1px solid var(--border);
      border-radius: 6px;
      padding: 0.6rem;
      font-size: 0.9rem;
    }
    textarea { min-height: 95px; resize: vertical; }
    .checkbox-group {
      display: flex;
      gap: 1.2rem;
      margin-top: 0.75rem;
      font-size: 0.85rem;
      align-items: center;
    }
    .checkbox-group label { margin: 0; display: flex; align-items: center; gap: 0.4rem; color: var(--text-main); cursor: pointer; }
    .btn {
      margin-top: 1rem;
      background: linear-gradient(90deg, var(--ibm-blue), var(--ms-teal));
      color: #fff;
      border: none;
      padding: 0.7rem 1.3rem;
      border-radius: 6px;
      font-weight: 600;
      cursor: pointer;
      width: 100%;
      font-size: 0.95rem;
    }
    .btn:hover { opacity: 0.92; }
    .semaforo-bar {
      display: flex;
      align-items: center;
      justify-content: space-between;
      padding: 0.75rem 1rem;
      border-radius: 8px;
      margin-bottom: 1rem;
      font-weight: 600;
      background: var(--bg-card);
      border: 1px solid var(--border);
    }
    .sem-VERDE { border-left: 6px solid var(--green); }
    .sem-AMBAR { border-left: 6px solid var(--amber); }
    .sem-ROJO { border-left: 6px solid var(--red); }
    .response-box {
      background: var(--bg-card);
      border: 1px solid var(--border);
      border-radius: 8px;
      padding: 1.1rem;
      white-space: pre-wrap;
      font-size: 0.92rem;
      margin-bottom: 1rem;
    }
    .citation-card {
      background: rgba(255,255,255,0.03);
      border: 1px solid var(--border);
      border-left: 4px solid var(--ibm-blue);
      border-radius: 6px;
      padding: 0.75rem;
      margin-bottom: 0.65rem;
      font-size: 0.84rem;
    }
    .mono { font-family: Consolas, monospace; font-size: 0.78rem; color: #82cfff; }
  </style>
</head>
<body>
  <header class="header">
    <div>
      <h1>⚖️ JullAssist v1.0 — Asistente Jurídico RAG Dual (IBM + Microsoft)</h1>
      <div class="badges">
        <span class="badge badge-ibm">IBM Granite 3.3 8B + Embedding R2 (768d) + Guardian 6D</span>
        <span class="badge badge-ms">Microsoft Phi-4 (Verificador Stanford RegLab & Silogismo)</span>
        <span class="badge badge-podman">Podman Rootless Enclave · Corpus JullBrain</span>
      </div>
    </div>
    <div id="conn-badge" class="mono">Conectando con núcleo RAG/ de JullBrain...</div>
  </header>

  <div class="grid">
    <aside class="panel">
      <h2>📊 Núcleo JullBrain & Parámetros</h2>
      <div id="corpus-stats">Cargando inventario...</div>

      <h2 style="margin-top:1.2rem;">⚙️ Configuración Dual IA</h2>
      <label for="mode-select">Modo de Orquestación IBM + Microsoft</label>
      <select id="mode-select">
        <option value="ibm_gen_ms_verifier">IBM Granite 3.3 (Generador) + Microsoft Phi-4 (Verificador Stanford)</option>
        <option value="ms_gen_ibm_guardian">Microsoft Phi-4 (Razonador) + IBM Granite Guardian 6D</option>
        <option value="dual_consensus_ibm_ms">Consenso Dual Paralelo (IBM Granite 3.3 + Microsoft Phi-4)</option>
      </select>

      <label for="cat-select">Filtro por Materia Jurídica (JullBrain RAG/)</label>
      <select id="cat-select">
        <option value="TODAS">Todas las Materias del Corpus</option>
      </select>

      <div class="checkbox-group">
        <label><input type="checkbox" id="chk-draft" /> Proyecto de Decisión (Sello BORRADOR)</label>
      </div>
      <div class="checkbox-group">
        <label><input type="checkbox" id="chk-pii" checked /> Redactar PII Venezolano (Cédula/RIF)</label>
      </div>
    </aside>

    <main class="panel">
      <h2>🔍 Consulta Jurídica Anclada al Corpus Cerrado (`JullBrain/RAG`)</h2>
      <textarea id="query-input" placeholder="Ejemplo: ¿Cuáles son los deberes esenciales del abogado según el Código de Ética Profesional o qué establece la Ley de Tierras sobre la adjudicación?"></textarea>
      <button class="btn" onclick="ejecutarConsulta()">Ejecutar Consulta RAG Dual (IBM Granite + Microsoft Phi-4)</button>

      <div id="result-container" style="margin-top:1.25rem; display:none;">
        <div id="semaforo-box" class="semaforo-bar sem-VERDE"></div>
        <div id="response-output" class="response-box"></div>
        <h2>📑 Citas Verificadas y Trazabilidad Forense (SHA-256)</h2>
        <div id="citations-output"></div>
      </div>
    </main>
  </div>

  <script>
    async function cargarEstado() {
      try {
        const res = await fetch('/api/v1/jullbrain/status');
        const data = await res.json();
        const inv = data.inventory || {};
        const params = data.effective_parameters || {};
        const ibm = params.ibm_models || {};
        const ms = params.microsoft_models || {};

        document.getElementById('conn-badge').textContent =
          `Núcleo Activo: ${data.active_chunks_indexed} fragmentos indexados`;

        document.getElementById('corpus-stats').innerHTML = `
          <div class="stat-row"><span>Normativas Markdown (Docling):</span><strong>${inv.markdown_documents_count || 0}</strong></div>
          <div class="stat-row"><span>Archivos Chunks Jerárquicos:</span><strong>${inv.chunk_files_count || 0}</strong></div>
          <div class="stat-row"><span>Fragmentos Activos en Memoria:</span><strong>${data.active_chunks_indexed || 0}</strong></div>
          <div class="stat-row"><span>Expedientes SHA-256:</span><strong>${inv.notebooks_count || 0}</strong></div>
          <div class="stat-row"><span>Modelo Generador IBM:</span><span class="mono">${ibm.ollama_tag || 'granite3.3:8b'}</span></div>
          <div class="stat-row"><span>Embeddings IBM (768d):</span><span class="mono">Granite R2</span></div>
          <div class="stat-row"><span>Guardrail Cognitivo 6D:</span><span class="mono">${ibm.guardian_model || 'granite3.2-guardian'}</span></div>
          <div class="stat-row"><span>Verificador Microsoft:</span><span class="mono">${ms.ollama_tag || 'phi4:14b'}</span></div>
          <div class="stat-row"><span>Temperatura / Seed:</span><span class="mono">${ibm.temperature ?? 0.0} / Seed ${ibm.fixed_seed ?? 42}</span></div>
        `;

        const catSelect = document.getElementById('cat-select');
        const cats = inv.categories || {};
        Object.keys(cats).sort().forEach(cat => {
          const opt = document.createElement('option');
          opt.value = cat;
          opt.textContent = `${cat} (${cats[cat]} docs)`;
          catSelect.appendChild(opt);
        });
      } catch (e) {
        document.getElementById('conn-badge').textContent = 'Error consultando estado';
      }
    }

    async function ejecutarConsulta() {
      const query = document.getElementById('query-input').value.trim();
      if (!query) return;

      const mode = document.getElementById('mode-select').value;
      const category = document.getElementById('cat-select').value;
      const isDraft = document.getElementById('chk-draft').checked;
      const redactPii = document.getElementById('chk-pii').checked;

      const container = document.getElementById('result-container');
      const respBox = document.getElementById('response-output');
      const semBox = document.getElementById('semaforo-box');
      const citBox = document.getElementById('citations-output');

      container.style.display = 'block';
      respBox.textContent = 'Ejecutando Guardrail IBM Granite Guardian 6D + Búsqueda Híbrida + Verificación Microsoft Phi-4...';
      citBox.innerHTML = '';

      const res = await fetch('/api/v1/query', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          query: query,
          category_filter: category === 'TODAS' ? null : category,
          orchestration_mode: mode,
          is_draft_decision: isDraft,
          redact_pii: redactPii,
          top_k: 20
        })
      });
      const data = await res.json();

      const sem = data.semaforo_stanford || 'VERDE';
      semBox.className = `semaforo-bar sem-${sem}`;
      const st = data.stanford_verification || {};
      semBox.innerHTML = `
        <span>Semáforo Anti-Alucinación Stanford RegLab: <strong>${sem}</strong> (${st.status || data.status})</span>
        <span class="mono">Tasa de Anclaje: ${st.tasa_anclaje_pct ?? 100}% | HMAC: ${(data.audit_hmac_sha256 || '').slice(0, 14)}...</span>
      `;

      respBox.textContent = data.response || '';

      const citations = data.citations || [];
      if (citations.length === 0) {
        citBox.innerHTML = '<div class="mono">Sin citas (Abstención o bloqueo de seguridad).</div>';
      } else {
        citBox.innerHTML = citations.map(c => `
          <div class="citation-card">
            <div><strong>${c.documento}</strong> (${c.categoria}) — <strong>${c.articulo}</strong> | Pág. ${c.pagina}</div>
            <div class="mono">Chunk ID: [${c.chunk_id}] | Confianza Reranker: ${c.nivel_confianza_pct}% | Gaceta: ${c.gaceta_oficial || 'N/A'} | SHA-256: ${(c.hash_pdf_sha256 || 'Verificado').slice(0, 16)}</div>
            <div style="margin-top:0.35rem; color:#cbd5e1;">"${c.fragmento_literal}"</div>
          </div>
        `).join('');
      }
    }

    cargarEstado();
  </script>
</body>
</html>
"""


if __name__ == "__main__":
    import uvicorn

    port = int(os.environ.get("JULLASSIST_PORT", "8090"))
    uvicorn.run("app:app", host="0.0.0.0", port=port, reload=False)

