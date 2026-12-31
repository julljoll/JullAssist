pub const PORTAL_CARBON_HTML: &str = r##"<!DOCTYPE html>
<html lang="es">
<head>
  <meta charset="utf-8" />
  <meta name="viewport" content="width=device-width, initial-scale=1.0" />
  <title>JullAssist v2.0 — Asistente Jurídico IBM Carbon (Harvey + Alexa)</title>
  <style>
    /* IBM Carbon Design System v11 Tokens — g100 (Default) & g10 (Paper) */
    :root, [data-carbon-theme="g100"] {
      --cds-background: #161616;
      --cds-layer-01: #262626;
      --cds-layer-02: #393939;
      --cds-layer-hover: #353535;
      --cds-border-subtle: #393939;
      --cds-border-strong: #6f6f6f;
      --cds-text-primary: #f4f4f4;
      --cds-text-secondary: #c6c6c6;
      --cds-text-helper: #a8a8a8;
      --cds-interactive: #0f62fe;
      --cds-interactive-hover: #0353e9;
      --cds-ai-accent: #4589ff;
      --cds-support-success: #42be65;
      --cds-support-warning: #f1c21b;
      --cds-support-error: #fa4d56;
      --cds-tag-blue-bg: #002d9c;
      --cds-tag-blue-fg: #a6c8ff;
      --cds-tag-green-bg: #0e6027;
      --cds-tag-green-fg: #a7f0ba;
      --cds-tag-red-bg: #750e13;
      --cds-tag-red-fg: #ffd7d9;
      --cds-tag-yellow-bg: #684e00;
      --cds-tag-yellow-fg: #fddc69;
    }
    [data-carbon-theme="g10"] {
      --cds-background: #f4f4f4;
      --cds-layer-01: #ffffff;
      --cds-layer-02: #e0e0e0;
      --cds-layer-hover: #e8e8e8;
      --cds-border-subtle: #e0e0e0;
      --cds-border-strong: #8d8d8d;
      --cds-text-primary: #161616;
      --cds-text-secondary: #525252;
      --cds-text-helper: #6f6f6f;
      --cds-interactive: #0f62fe;
      --cds-interactive-hover: #0353e9;
      --cds-ai-accent: #0f62fe;
      --cds-support-success: #24a148;
      --cds-support-warning: #f1c21b;
      --cds-support-error: #da1e28;
      --cds-tag-blue-bg: #d0e2ff;
      --cds-tag-blue-fg: #0043ce;
      --cds-tag-green-bg: #defbe6;
      --cds-tag-green-fg: #0e6027;
      --cds-tag-red-bg: #ffd7d9;
      --cds-tag-red-fg: #a2191f;
      --cds-tag-yellow-bg: #fcf4d6;
      --cds-tag-yellow-fg: #684e00;
    }

    * { box-sizing: border-box; margin: 0; padding: 0; }
    body {
      background: var(--cds-background);
      color: var(--cds-text-primary);
      font-family: 'IBM Plex Sans', 'Segoe UI', system-ui, -apple-system, sans-serif;
      font-size: 14px;
      line-height: 1.5;
      min-height: 100vh;
      display: flex;
      flex-direction: column;
    }
    .mono { font-family: 'IBM Plex Mono', Consolas, monospace; font-size: 12px; }
    .serif { font-family: 'IBM Plex Serif', Georgia, serif; }

    /* Carbon UI Shell Header (48px) */
    .cds--header {
      height: 48px;
      background: #161616;
      color: #f4f4f4;
      border-bottom: 1px solid #393939;
      display: flex;
      align-items: center;
      justify-content: space-between;
      padding: 0 1rem;
      position: sticky;
      top: 0;
      z-index: 100;
    }
    .cds--header__brand {
      display: flex;
      align-items: center;
      gap: 0.75rem;
      font-weight: 600;
      font-size: 14px;
      letter-spacing: 0.16px;
    }
    .cds--header__nav {
      display: flex;
      height: 100%;
      align-items: center;
      gap: 0.25rem;
    }
    .cds--header__tab {
      background: transparent;
      border: none;
      color: #c6c6c6;
      height: 100%;
      padding: 0 1rem;
      cursor: pointer;
      font-size: 14px;
      border-bottom: 2px solid transparent;
      transition: background 0.15s, color 0.15s;
    }
    .cds--header__tab:hover { background: #262626; color: #f4f4f4; }
    .cds--header__tab.active { color: #f4f4f4; border-bottom-color: var(--cds-interactive); background: #262626; }
    .cds--header__actions { display: flex; align-items: center; gap: 0.5rem; }

    /* Carbon AI Label */
    .cds--ai-label {
      display: inline-flex;
      align-items: center;
      gap: 0.35rem;
      padding: 2px 8px;
      font-size: 11px;
      font-weight: 600;
      border: 1px solid var(--cds-ai-accent);
      background: linear-gradient(135deg, rgba(15,98,254,0.18), rgba(69,137,255,0.06));
      color: var(--cds-ai-accent);
      cursor: pointer;
    }

    /* IBM 2x Grid (16 Columns Responsive) */
    .cds--grid {
      display: grid;
      grid-template-columns: repeat(16, 1fr);
      gap: 1rem;
      padding: 1rem;
      flex: 1;
      max-width: 1600px;
      width: 100%;
      margin: 0 auto;
    }
    .col-left { grid-column: span 4; display: flex; flex-direction: column; gap: 1rem; }
    .col-center { grid-column: span 8; display: flex; flex-direction: column; gap: 1rem; }
    .col-right { grid-column: span 4; display: flex; flex-direction: column; gap: 1rem; }
    @media (max-width: 1180px) {
      .col-left { grid-column: span 5; }
      .col-center { grid-column: span 11; }
      .col-right { grid-column: span 16; }
    }
    @media (max-width: 820px) {
      .col-left, .col-center, .col-right { grid-column: span 16; }
    }

    /* Carbon Tile */
    .cds--tile {
      background: var(--cds-layer-01);
      border: 1px solid var(--cds-border-subtle);
      padding: 1rem;
    }
    .cds--tile-title {
      font-size: 14px;
      font-weight: 600;
      margin-bottom: 0.75rem;
      display: flex;
      justify-content: space-between;
      align-items: center;
      border-bottom: 1px solid var(--cds-border-subtle);
      padding-bottom: 0.5rem;
    }

    /* Carbon Form Controls */
    .cds--label {
      display: block;
      font-size: 12px;
      color: var(--cds-text-secondary);
      margin: 0.75rem 0 0.25rem;
      letter-spacing: 0.32px;
    }
    .cds--select, .cds--text-input, .cds--textarea {
      width: 100%;
      background: var(--cds-layer-02);
      color: var(--cds-text-primary);
      border: none;
      border-bottom: 1px solid var(--cds-border-strong);
      padding: 0.625rem 0.75rem;
      font-family: inherit;
      font-size: 14px;
      outline: none;
    }
    .cds--select:focus, .cds--text-input:focus, .cds--textarea:focus {
      outline: 2px solid var(--cds-interactive);
      outline-offset: -2px;
    }
    .cds--textarea { min-height: 110px; resize: vertical; }

    /* Carbon Buttons (0px radius) */
    .cds--btn {
      border: none;
      padding: 0.75rem 1rem;
      font-size: 14px;
      font-weight: 400;
      cursor: pointer;
      display: inline-flex;
      align-items: center;
      justify-content: center;
      gap: 0.5rem;
      transition: background 0.12s;
    }
    .cds--btn--primary { background: var(--cds-interactive); color: #ffffff; }
    .cds--btn--primary:hover { background: var(--cds-interactive-hover); }
    .cds--btn--secondary { background: var(--cds-layer-02); color: var(--cds-text-primary); border: 1px solid var(--cds-border-strong); }
    .cds--btn--ghost { background: transparent; color: #f4f4f4; padding: 0.4rem 0.75rem; font-size: 12px; border: 1px solid #525252; }
    .cds--btn--ghost:hover { background: #353535; }

    /* Carbon Tags */
    .cds--tag {
      display: inline-flex;
      align-items: center;
      padding: 2px 8px;
      border-radius: 999px;
      font-size: 12px;
      font-weight: 500;
    }
    .cds--tag--blue { background: var(--cds-tag-blue-bg); color: var(--cds-tag-blue-fg); }
    .cds--tag--green { background: var(--cds-tag-green-bg); color: var(--cds-tag-green-fg); }
    .cds--tag--yellow { background: var(--cds-tag-yellow-bg); color: var(--cds-tag-yellow-fg); }
    .cds--tag--red { background: var(--cds-tag-red-bg); color: var(--cds-tag-red-fg); }

    /* Carbon Inline Notification (Semáforo) */
    .cds--inline-notification {
      display: flex;
      justify-content: space-between;
      align-items: center;
      padding: 0.75rem 1rem;
      background: var(--cds-layer-02);
      border-left: 3px solid var(--cds-support-success);
      margin-bottom: 1rem;
      gap: 1rem;
    }
    .sem-VERDE { border-left-color: var(--cds-support-success); }
    .sem-AMBAR { border-left-color: var(--cds-support-warning); }
    .sem-ROJO { border-left-color: var(--cds-support-error); }

    .stat-row {
      display: flex;
      justify-content: space-between;
      padding: 0.4rem 0;
      border-bottom: 1px solid var(--cds-border-subtle);
      font-size: 13px;
    }
    .response-body {
      background: var(--cds-background);
      border: 1px solid var(--cds-border-subtle);
      padding: 1.25rem;
      white-space: pre-wrap;
      line-height: 1.65;
      font-size: 14px;
    }
    .citation-item {
      border-left: 3px solid var(--cds-interactive);
      background: var(--cds-layer-02);
      padding: 0.75rem;
      margin-bottom: 0.75rem;
    }

    /* Alexa Voice Mode */
    .alexa-stage {
      display: none;
      flex-direction: column;
      align-items: center;
      justify-content: center;
      text-align: center;
      padding: 2.5rem 1.5rem;
      gap: 1.25rem;
    }
    .alexa-orb {
      width: 132px;
      height: 132px;
      border-radius: 50%;
      background: radial-gradient(circle at 35% 35%, #4589ff, #0f62fe 60%, #001d6c);
      display: flex;
      align-items: center;
      justify-content: center;
      color: #fff;
      font-weight: 600;
      cursor: pointer;
      border: 3px solid #78a9ff;
      box-shadow: 0 0 28px rgba(15, 98, 254, 0.45);
      transition: transform 0.2s cubic-bezier(0.2, 0, 0.38, 0.9);
    }
    .alexa-orb.listening {
      transform: scale(1.08);
      box-shadow: 0 0 42px rgba(66, 190, 101, 0.7);
      border-color: #42be65;
    }

    /* Audit Table */
    .cds--data-table { width: 100%; border-collapse: collapse; font-size: 12px; }
    .cds--data-table th, .cds--data-table td {
      text-align: left;
      padding: 0.6rem;
      border-bottom: 1px solid var(--cds-border-subtle);
    }
    .cds--data-table th { background: var(--cds-layer-02); font-weight: 600; }
  </style>
</head>
<body data-carbon-theme="g100">
  <header class="cds--header">
    <div class="cds--header__brand">
      <span>IBM</span>
      <span style="color:#6f6f6f">|</span>
      <span>JullAssist v2.0 · Rust Legal-RAG</span>
      <span class="cds--ai-label" title="IBM Granite 3.3 8B + Guardian 6D | T=0.0 | Seed=42">AI · 100% IBM</span>
    </div>
    <nav class="cds--header__nav">
      <button class="cds--header__tab active" id="tab-harvey" onclick="switchView('harvey')">Estudio Harvey</button>
      <button class="cds--header__tab" id="tab-alexa" onclick="switchView('alexa')">Alexa Jurídica (Voz)</button>
      <button class="cds--header__tab" id="tab-audit" onclick="switchView('audit')">Auditoría Forense</button>
    </nav>
    <div class="cds--header__actions">
      <span id="conn-pill" class="cds--tag cds--tag--blue mono">Sincronizando JullBrain...</span>
      <button class="cds--btn--ghost" onclick="toggleTheme()">Tema g100/g10</button>
    </div>
  </header>

  <!-- VISTA HARVEY + ALEXA -->
  <div id="view-workspace" class="cds--grid">
    <!-- Columna Izquierda: Núcleo & Controles -->
    <aside class="col-left">
      <section class="cds--tile">
        <div class="cds--tile-title">
          <span>Núcleo JullBrain RAG</span>
          <span class="cds--tag cds--tag--green">Cerrado SHA-256</span>
        </div>
        <div id="corpus-stats">Cargando inventario...</div>
      </section>

      <section class="cds--tile">
        <div class="cds--tile-title">
          <span>Parámetros Jurídicos (Venezuela)</span>
          <span class="cds--ai-label">T=0.0</span>
        </div>
        <label class="cds--label" for="cat-select">Rama / Categoría Normativa</label>
        <select id="cat-select" class="cds--select">
          <option value="TODAS">Todas las Leyes Venezolanas</option>
        </select>

        <label class="cds--label" for="mode-select">Modo de Orquestación IBM</label>
        <select id="mode-select" class="cds--select">
          <option value="harvey_deep_analysis">Harvey — Dictamen y Silogismo Profundo</option>
          <option value="ibm_granite_guardian_verified">Estándar — Granite 3.3 + Guardian 6D</option>
          <option value="alexa_voice_brief">Alexa — Respuesta Breve para Voz</option>
        </select>

        <div style="margin-top:0.9rem; display:flex; flex-direction:column; gap:0.5rem;">
          <label style="display:flex; align-items:center; gap:0.5rem; cursor:pointer;">
            <input type="checkbox" id="chk-draft" />
            <span>Proyecto de Decisión (Sello BORRADOR CNJ)</span>
          </label>
          <label style="display:flex; align-items:center; gap:0.5rem; cursor:pointer;">
            <input type="checkbox" id="chk-pii" checked />
            <span>Proteger PII Venezolano (Cédula / RIF / Tel.)</span>
          </label>
          <label style="display:flex; align-items:center; gap:0.5rem; cursor:pointer;">
            <input type="checkbox" id="chk-tts" checked />
            <span>Leer respuesta en voz alta (es-VE)</span>
          </label>
        </div>
      </section>
    </aside>

    <!-- Columna Central: Consulta Harvey o Escenario Alexa -->
    <main class="col-center">
      <!-- Modo Harvey -->
      <section id="harvey-panel" class="cds--tile">
        <div class="cds--tile-title">
          <span>Consulta Jurídica Anclada (Derecho Venezolano)</span>
          <span class="mono" style="color:var(--cds-text-helper)">IBM Granite 3.3 8B + Guardian 6D</span>
        </div>
        <textarea id="query-input" class="cds--textarea" placeholder="Ej.: ¿Qué establece el Código de Ética Profesional del Abogado sobre el secreto profesional o el artículo 49 de la CRBV sobre el debido proceso?"></textarea>
        <div style="display:flex; gap:0.75rem; margin-top:0.75rem;">
          <button class="cds--btn cds--btn--primary" style="flex:1" onclick="ejecutarConsulta(false)">Consultar Corpus JullBrain</button>
          <button class="cds--btn cds--btn--secondary" onclick="toggleVoiceDictation()">Dictar (Voz ES)</button>
        </div>
      </section>

      <!-- Modo Alexa -->
      <section id="alexa-panel" class="cds--tile alexa-stage">
        <span class="cds--ai-label">IBM Granite Speech ASR + Granite 3.3 RAG</span>
        <h2 style="font-size:20px; font-weight:400;">Asistente Jurídica por Voz — Derecho Venezolano</h2>
        <p style="color:var(--cds-text-secondary); max-width:520px;">
          Presiona el orbe para preguntar en voz alta. Toda respuesta se verifica contra las leyes de JullBrain antes de hablar.
        </p>
        <button id="alexa-orb" class="alexa-orb" onclick="toggleVoiceDictation()">
          <span id="alexa-orb-label">HABLAR</span>
        </button>
        <div id="alexa-transcript" class="mono" style="color:var(--cds-ai-accent); min-height:20px;"></div>
      </section>

      <!-- Resultado Compartido -->
      <section id="result-panel" class="cds--tile" style="display:none;">
        <div id="semaforo-bar" class="cds--inline-notification sem-VERDE"></div>
        <div id="response-output" class="response-body serif"></div>
        <div id="ai-explain-bar" class="mono" style="margin-top:0.75rem; color:var(--cds-text-helper);"></div>
      </section>
    </main>

    <!-- Columna Derecha: Citas Literales y Trazabilidad -->
    <aside class="col-right">
      <section class="cds--tile">
        <div class="cds--tile-title">
          <span>Evidencia Literal y SHA-256</span>
          <span class="cds--tag cds--tag--blue" id="cit-count-tag">0 citas</span>
        </div>
        <div id="citations-output">
          <p style="color:var(--cds-text-helper); font-size:13px;">
            Las disposiciones legales verificadas aparecerán aquí con su Gaceta Oficial, estado de vigencia y hash SHA-256.
          </p>
        </div>
      </section>
    </aside>
  </div>

  <!-- VISTA AUDITORÍA FORENSE -->
  <div id="view-audit" class="cds--grid" style="display:none;">
    <section class="cds--tile" style="grid-column: span 16;">
      <div class="cds--tile-title">
        <span>Cadena de Custodia Inmutable HMAC-SHA256 (ISO/IEC 27037)</span>
        <button class="cds--btn cds--btn--primary" onclick="cargarAuditoria()">Verificar Cadena</button>
      </div>
      <div id="audit-integrity-bar" class="cds--inline-notification sem-VERDE">Cargando integridad...</div>
      <table class="cds--data-table">
        <thead>
          <tr>
            <th>Fecha UTC</th>
            <th>Evento</th>
            <th>Severidad</th>
            <th>Operador</th>
            <th>HMAC-SHA256</th>
          </tr>
        </thead>
        <tbody id="audit-tbody"></tbody>
      </table>
    </section>
  </div>

  <script>
    let activeView = 'harvey';
    let recognition = null;
    let isListening = false;

    function toggleTheme() {
      const b = document.body;
      b.setAttribute('data-carbon-theme', b.getAttribute('data-carbon-theme') === 'g100' ? 'g10' : 'g100');
    }

    function switchView(view) {
      activeView = view;
      document.querySelectorAll('.cds--header__tab').forEach(t => t.classList.remove('active'));
      document.getElementById('tab-' + view).classList.add('active');

      const ws = document.getElementById('view-workspace');
      const au = document.getElementById('view-audit');
      const hp = document.getElementById('harvey-panel');
      const ap = document.getElementById('alexa-panel');

      if (view === 'audit') {
        ws.style.display = 'none';
        au.style.display = 'grid';
        cargarAuditoria();
        return;
      }
      ws.style.display = 'grid';
      au.style.display = 'none';
      if (view === 'alexa') {
        hp.style.display = 'none';
        ap.style.display = 'flex';
        document.getElementById('mode-select').value = 'alexa_voice_brief';
      } else {
        hp.style.display = 'block';
        ap.style.display = 'none';
        document.getElementById('mode-select').value = 'harvey_deep_analysis';
      }
    }

    async function cargarEstado() {
      try {
        const res = await fetch('/api/v1/jullbrain/status');
        const data = await res.json();
        const inv = data.inventory || {};
        const ibm = (data.effective_parameters || {}).ibm_models || {};

        document.getElementById('conn-pill').textContent = `${data.active_chunks_indexed || 0} fragmentos · Rust OK`;
        document.getElementById('corpus-stats').innerHTML = `
          <div class="stat-row"><span>Leyes Markdown (Docling)</span><strong>${inv.markdown_documents_count || 0}</strong></div>
          <div class="stat-row"><span>Archivos Chunks JSON</span><strong>${inv.chunk_files_count || 0}</strong></div>
          <div class="stat-row"><span>Fragmentos Indexados</span><strong>${data.active_chunks_indexed || 0}</strong></div>
          <div class="stat-row"><span>Generador IBM</span><span class="mono">${ibm.ollama_llm_tag || 'granite3.3:8b'}</span></div>
          <div class="stat-row"><span>Guardrail 6D</span><span class="mono">${ibm.ollama_guardian_tag || 'granite3.2-guardian'}</span></div>
          <div class="stat-row"><span>Voz ASR IBM</span><span class="mono">Granite Speech</span></div>
          <div class="stat-row"><span>Temp / Seed</span><span class="mono">${ibm.temperature ?? 0.0} / ${ibm.fixed_seed ?? 42}</span></div>
        `;

        const catSel = document.getElementById('cat-select');
        catSel.innerHTML = '<option value="TODAS">Todas las Leyes Venezolanas</option>';
        const cats = inv.categories || {};
        Object.keys(cats).sort().forEach(c => {
          const opt = document.createElement('option');
          opt.value = c;
          opt.textContent = `${c} (${cats[c]})`;
          catSel.appendChild(opt);
        });
      } catch (e) {
        document.getElementById('conn-pill').textContent = 'Sin conexión API';
      }
    }

    function speakSpanish(text) {
      if (!document.getElementById('chk-tts').checked || !('speechSynthesis' in window)) return;
      window.speechSynthesis.cancel();
      const utter = new SpeechSynthesisUtterance(text);
      utter.lang = 'es-VE';
      utter.rate = 1.02;
      window.speechSynthesis.speak(utter);
    }

    function toggleVoiceDictation() {
      const SpeechRec = window.SpeechRecognition || window.webkitSpeechRecognition;
      if (!SpeechRec) {
        alert('Tu navegador no soporta reconocimiento de voz Web Speech. Escribe tu consulta en el panel Harvey.');
        return;
      }
      if (isListening && recognition) {
        recognition.stop();
        return;
      }
      recognition = new SpeechRec();
      recognition.lang = 'es-VE';
      recognition.interimResults = false;
      recognition.maxAlternatives = 1;

      const orb = document.getElementById('alexa-orb');
      const orbLabel = document.getElementById('alexa-orb-label');
      const trBox = document.getElementById('alexa-transcript');

      recognition.onstart = () => {
        isListening = true;
        orb.classList.add('listening');
        orbLabel.textContent = 'ESCUCHANDO...';
        trBox.textContent = 'Escuchando consulta jurídica en español...';
      };
      recognition.onresult = (ev) => {
        const transcript = ev.results[0][0].transcript;
        trBox.textContent = `Consulta detectada: "${transcript}"`;
        document.getElementById('query-input').value = transcript;
        ejecutarConsulta(true);
      };
      recognition.onerror = (ev) => {
        if (ev.error === 'network') {
          trBox.textContent = 'Modo 100% Offline: Web Speech del navegador requiere red o IBM Granite Speech local. Usa el panel Harvey (la lectura hablada TTS sí funciona sin red).';
        } else {
          trBox.textContent = `Aviso de micrófono: ${ev.error}`;
        }
      };
      recognition.onend = () => {
        isListening = false;
        orb.classList.remove('listening');
        orbLabel.textContent = 'HABLAR';
      };
      recognition.start();
    }

    async function ejecutarConsulta(fromVoice) {
      const query = document.getElementById('query-input').value.trim();
      if (!query) return;

      const panel = document.getElementById('result-panel');
      const out = document.getElementById('response-output');
      const semBar = document.getElementById('semaforo-bar');
      const citOut = document.getElementById('citations-output');
      const citTag = document.getElementById('cit-count-tag');
      const expBar = document.getElementById('ai-explain-bar');

      panel.style.display = 'block';
      out.textContent = 'Ejecutando IBM Granite Guardian 6D + Motor Híbrido Rust + IBM Granite 3.3...';
      citOut.innerHTML = '';

      const res = await fetch('/api/v1/query', {
        method: 'POST',
        headers: { 'Content-Type': 'application/json' },
        body: JSON.stringify({
          query,
          category_filter: document.getElementById('cat-select').value === 'TODAS' ? null : document.getElementById('cat-select').value,
          orchestration_mode: fromVoice ? 'alexa_voice_brief' : document.getElementById('mode-select').value,
          is_draft_decision: document.getElementById('chk-draft').checked,
          redact_pii: document.getElementById('chk-pii').checked,
          top_k: 20
        })
      });
      const data = await res.json();

      const sem = data.semaforo_stanford || 'VERDE';
      semBar.className = `cds--inline-notification sem-${sem}`;
      const st = data.stanford_verification || {};
      const tagClass = sem === 'VERDE' ? 'green' : (sem === 'AMBAR' ? 'yellow' : 'red');
      semBar.innerHTML = `
        <div>
          <span class="cds--tag cds--tag--${tagClass}">Semáforo ${sem}</span>
          <strong style="margin-left:0.5rem;">${st.status || data.status}</strong>
        </div>
        <span class="mono">Anclaje: ${st.tasa_anclaje_pct ?? 100}% | HMAC: ${(data.audit_hmac_sha256 || '').slice(0, 14)}...</span>
      `;

      out.textContent = data.response || '';
      const mu = data.models_used || {};
      expBar.textContent = `Explicabilidad Carbon AI: ${mu.inference_runtime || 'IBM Granite'} | Guardrail: ${mu.ibm_guardian || 'granite3.2-guardian'}`;

      const citations = data.citations || [];
      citTag.textContent = `${citations.length} citas`;
      citOut.innerHTML = citations.length === 0
        ? '<p class="mono" style="color:var(--cds-text-helper)">Sin citas (Abstención o bloqueo).</p>'
        : citations.map(c => `
          <div class="citation-item">
            <div style="display:flex; justify-content:space-between; gap:0.5rem;">
              <strong>${c.documento}</strong>
              <span class="cds--tag ${c.estado_vigencia === 'HISTORICO' ? 'cds--tag--yellow' : 'cds--tag--green'}">${c.estado_vigencia}</span>
            </div>
            <div class="mono" style="margin:0.25rem 0; color:var(--cds-ai-accent);">
              ${c.articulo} · Pág. ${c.pagina} · [${c.chunk_id}] · ${c.nivel_confianza_pct}%
            </div>
            <div style="font-size:12px; color:var(--cds-text-secondary);">"${c.fragmento_literal}"</div>
          </div>
        `).join('');

      if (fromVoice || activeView === 'alexa') {
        speakSpanish(data.voice_summary || data.response);
      }
    }

    async function cargarAuditoria() {
      const res = await fetch('/api/v1/security/audit?limit=25');
      const data = await res.json();
      const ci = data.chain_integrity || {};
      const bar = document.getElementById('audit-integrity-bar');
      bar.className = `cds--inline-notification ${ci.valid ? 'sem-VERDE' : 'sem-ROJO'}`;
      bar.innerHTML = `<strong>Estado Cadena: ${ci.status}</strong><span class="mono">Eventos: ${ci.total_events} | Último Hash: ${(ci.last_chain_hash || '').slice(0, 20)}...</span>`;

      const tbody = document.getElementById('audit-tbody');
      tbody.innerHTML = (data.events || []).map(ev => `
        <tr>
          <td class="mono">${ev.timestamp_utc || ''}</td>
          <td>${ev.event_type || ''}</td>
          <td><span class="cds--tag ${ev.severity === 'WARNING' || ev.severity === 'CRITICAL' ? 'cds--tag--red' : 'cds--tag--blue'}">${ev.severity}</span></td>
          <td>${ev.user_id || ''}</td>
          <td class="mono">${(ev.hmac_sha256 || '').slice(0, 24)}...</td>
        </tr>
      `).join('');
    }

    cargarEstado();
  </script>
</body>
</html>
"##;
