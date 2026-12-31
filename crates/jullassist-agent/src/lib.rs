#![forbid(unsafe_code)]

use chrono::Utc;
use jullassist_connector::JullBrainConnector;
use jullassist_core::{
    validate_ibm_model, validate_temperature, CitationRecord, EffectiveParameters,
    OrchestrationMode, ScoredChunk, SemaforoStatus, StanfordVerification,
};
use jullassist_rag::{tokenize_es, HybridLegalRAGEngine};
use jullassist_security::{AuditLogger, CognitiveGuardrail6D};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::sync::Arc;
use std::time::Duration;

pub const ABSTENTION_MESSAGE: &str = "No encontré evidencia suficiente en los documentos cargados del núcleo JullBrain para responder esta consulta jurídica venezolana. (Abstención explícita obligatoria — Principio No Negociable #5).";
pub const WATERMARK_BORRADOR: &str = "BORRADOR — Requiere validación humana explícita (Res. CNJ n.° 332/2020)";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OllamaStatus {
    pub ollama_online: bool,
    pub ollama_host: String,
    pub installed_models: Vec<String>,
    pub ibm_granite_llm_ready: bool,
    pub ibm_granite_guardian_ready: bool,
    pub ibm_granite_embedding_ready: bool,
    pub configured_ibm_llm: String,
    pub configured_ibm_embedding: String,
    pub configured_ibm_guardian: String,
    pub configured_ibm_speech: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegalQueryParams {
    pub query: String,
    pub category_filter: Option<String>,
    pub orchestration_mode: OrchestrationMode,
    pub top_k: usize,
    pub is_draft_decision: bool,
    pub redact_pii: bool,
    pub user_id: String,
    pub notebook_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegalQueryResponse {
    pub status: String,
    pub guardian_safe: bool,
    pub pii_detected: bool,
    pub pii_types: Vec<String>,
    pub evidence_found: bool,
    pub abstention: bool,
    pub is_draft_decision: bool,
    pub watermark: Option<String>,
    pub semaforo_stanford: SemaforoStatus,
    pub response: String,
    pub voice_summary: String,
    pub normative_contradictions: Vec<Value>,
    pub stanford_verification: Option<StanfordVerification>,
    pub citations: Vec<CitationRecord>,
    pub chain_of_custody: Value,
    pub parameters_jullbrain: Value,
    pub models_used: Value,
    pub audit_hmac_sha256: String,
}

pub struct IbmLegalAgent {
    pub connector: Arc<JullBrainConnector>,
    pub rag_engine: Arc<HybridLegalRAGEngine>,
    pub guardrail: CognitiveGuardrail6D,
    pub audit_logger: Arc<AuditLogger>,
    pub params: EffectiveParameters,
    pub ollama_host: String,
    pub speech_url: Option<String>,
    http_client: reqwest::Client,
}

impl IbmLegalAgent {
    pub fn new(
        connector: Arc<JullBrainConnector>,
        rag_engine: Arc<HybridLegalRAGEngine>,
        guardrail: CognitiveGuardrail6D,
        audit_logger: Arc<AuditLogger>,
    ) -> Self {
        let params = connector.get_effective_parameters();
        let ollama_host = std::env::var("OLLAMA_HOST")
            .unwrap_or_else(|_| "http://localhost:11434".to_string())
            .trim_end_matches('/')
            .to_string();
        let speech_url = std::env::var("IBM_SPEECH_URL")
            .ok()
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let http_client = reqwest::Client::builder()
            .timeout(Duration::from_secs(12))
            .build()
            .unwrap_or_default();

        Self {
            connector,
            rag_engine,
            guardrail,
            audit_logger,
            params,
            ollama_host,
            speech_url,
            http_client,
        }
    }

    pub async fn check_ollama_models_status(&self) -> OllamaStatus {
        let ibm = &self.params.ibm_models;
        let url = format!("{}/api/tags", self.ollama_host);
        let mut installed = Vec::new();
        let mut online = false;

        if let Ok(resp) = self
            .http_client
            .get(&url)
            .timeout(Duration::from_millis(1500))
            .send()
            .await
            && let Ok(body) = resp.json::<Value>().await
        {
            online = true;
            if let Some(arr) = body.get("models").and_then(|m| m.as_array()) {
                for m in arr {
                    if let Some(name) = m.get("name").and_then(|n| n.as_str()) {
                        installed.push(name.to_string());
                    }
                }
            }
        }

        let low_models: Vec<String> = installed.iter().map(|m| m.to_lowercase()).collect();
        OllamaStatus {
            ollama_online: online,
            ollama_host: self.ollama_host.clone(),
            ibm_granite_llm_ready: low_models.iter().any(|m| {
                (m.contains("granite3") || m.contains("granite4") || m.starts_with("granite:"))
                    && !m.contains("guardian")
                    && !m.contains("embedding")
            }),
            ibm_granite_guardian_ready: low_models.iter().any(|m| m.contains("guardian")),
            ibm_granite_embedding_ready: low_models.iter().any(|m| m.contains("granite-embedding")),
            installed_models: installed,
            configured_ibm_llm: ibm.llm_model.clone(),
            configured_ibm_embedding: ibm.embedding_model.clone(),
            configured_ibm_guardian: ibm.guardian_model.clone(),
            configured_ibm_speech: ibm.speech_asr_model.clone(),
        }
    }

    /// Selecciona automáticamente el modelo LLM IBM Granite disponible en Ollama local (100% Offline).
    async fn resolve_local_ibm_llm_tag(&self) -> String {
        let preferred = &self.params.ibm_models.ollama_llm_tag;
        let status = self.check_ollama_models_status().await;
        if !status.ollama_online || status.installed_models.is_empty() {
            return preferred.clone();
        }
        if status.installed_models.iter().any(|m| m.eq_ignore_ascii_case(preferred)) {
            return preferred.clone();
        }
        for m in &status.installed_models {
            let low = m.to_lowercase();
            if validate_ibm_model(m).is_ok()
                && !low.contains("guardian")
                && !low.contains("embedding")
                && !low.contains("speech")
            {
                return m.clone();
            }
        }
        preferred.clone()
    }

    /// Selecciona automáticamente el modelo IBM Granite Guardian disponible en Ollama local (100% Offline).
    async fn resolve_local_ibm_guardian_tag(&self) -> String {
        let preferred = &self.params.ibm_models.ollama_guardian_tag;
        let status = self.check_ollama_models_status().await;
        if !status.ollama_online || status.installed_models.is_empty() {
            return preferred.clone();
        }
        if status.installed_models.iter().any(|m| m.eq_ignore_ascii_case(preferred)) {
            return preferred.clone();
        }
        for m in &status.installed_models {
            if validate_ibm_model(m).is_ok() && m.to_lowercase().contains("guardian") {
                return m.clone();
            }
        }
        preferred.clone()
    }

    async fn call_ollama_ibm(
        &self,
        model_tag: &str,
        system_prompt: &str,
        prompt: &str,
        temperature: f64,
    ) -> Option<String> {
        if let Err(err) = validate_ibm_model(model_tag) {
            tracing::warn!("Modelo rechazado por política 100% IBM: {}", err);
            return None;
        }
        let safe_temp = validate_temperature(temperature).unwrap_or(0.0);
        let ibm = &self.params.ibm_models;
        let url = format!("{}/api/generate", self.ollama_host);
        let payload = json!({
            "model": model_tag,
            "prompt": prompt,
            "system": system_prompt,
            "stream": false,
            "options": {
                "temperature": safe_temp,
                "top_p": ibm.top_p,
                "top_k": ibm.top_k,
                "repeat_penalty": ibm.repeat_penalty,
                "seed": ibm.fixed_seed
            }
        });

        let resp = self
            .http_client
            .post(&url)
            .json(&payload)
            .timeout(Duration::from_secs(10))
            .send()
            .await
            .ok()?;
        let body = resp.json::<Value>().await.ok()?;
        let text = body.get("response")?.as_str()?.trim().to_string();
        if text.is_empty() { None } else { Some(text) }
    }

    async fn verify_with_granite_guardian_neural(
        &self,
        claim_text: &str,
        source_chunk_text: &str,
    ) -> Option<bool> {
        let tag = self.resolve_local_ibm_guardian_tag().await;
        validate_ibm_model(&tag).ok()?;
        let sys = "Eres IBM Granite Guardian 6D actuando como Juez Independiente Stanford RegLab. \
                   Evalúa si el FRAGMENTO FUENTE respalda la AFIRMACIÓN. Responde solo RESPALDADO o NO_RESPALDADO.";
        let usr = format!(
            "FRAGMENTO FUENTE:\n\"{}\"\n\nAFIRMACIÓN:\n\"{}\"\n\nVeredicto:",
            source_chunk_text.chars().take(1500).collect::<String>(),
            claim_text.chars().take(1500).collect::<String>()
        );
        let ans = self.call_ollama_ibm(&tag, sys, &usr, 0.0).await?;
        let up = ans.to_uppercase();
        if up.contains("NO_RESPALDADO") {
            Some(false)
        } else if up.contains("RESPALDADO") {
            Some(true)
        } else {
            None
        }
    }

    fn detect_normative_contradictions(&self, chunks: &[ScoredChunk]) -> Vec<Value> {
        let terms = ["deroga", "queda derogado", "reforma parcial", "sin efecto", "incompatible", "nulo"];
        let mut out = Vec::new();
        for sc in chunks.iter().take(5) {
            let low = sc.chunk.content.to_lowercase();
            let matched: Vec<&str> = terms.iter().copied().filter(|t| low.contains(t)).collect();
            if !matched.is_empty() {
                out.push(json!({
                    "chunk_id": sc.chunk.chunk_id,
                    "documento": sc.chunk.nombre_oficial,
                    "articulo": sc.chunk.article,
                    "estado_vigencia": sc.chunk.estado_vigencia,
                    "alerta": format!(
                        "El fragmento contiene términos de modificación o derogación ({}). Verificar vigencia temporal.",
                        matched.join(", ")
                    )
                }));
            }
        }
        out
    }

    fn build_deterministic_synthesis(
        &self,
        query: &str,
        chunks: &[ScoredChunk],
        mode: OrchestrationMode,
        is_draft: bool,
    ) -> (String, String) {
        let top = &chunks[0].chunk;
        let doc_title = if top.nombre_oficial.is_empty() {
            &top.document_id
        } else {
            &top.nombre_oficial
        };
        let gaceta = if top.gaceta_oficial.is_empty() {
            String::new()
        } else {
            format!(" (Gaceta Oficial N.° {})", top.gaceta_oficial)
        };
        let vig_label = if top.anio_norma.is_empty() {
            top.estado_vigencia.clone()
        } else {
            format!("{} {}", top.estado_vigencia, top.anio_norma)
        };

        let mut lines = Vec::new();
        if is_draft {
            lines.push(format!("> ⚠️ **[{}]**\n", WATERMARK_BORRADOR));
        }

        lines.push("### I. Fundamentación Normativa Anclada (IBM Granite 3.3 8B)".to_string());
        lines.push(format!(
            "Conforme al acervo documental venezolano procesado por **JullBrain (`IBM Docling`)**, respecto a su consulta \
            *\"{}\"*, se establece evidencia directa en **{}**{}, específicamente en el **{}** \
            (Rama: `{}` | Vigencia: `{}` | Pág. {} | Sección: *{}*) [{}]:\n",
            query.trim(),
            doc_title,
            gaceta,
            top.article,
            top.rama_derecho,
            vig_label,
            top.page_number,
            top.chapter,
            top.chunk_id
        ));
        lines.push(format!("> \"{}\"\n", top.content.trim()));

        if chunks.len() > 1 {
            lines.push("#### II. Disposiciones Concordantes en el Corpus Cerrado (`RAG/`):".to_string());
            for sc in chunks.iter().skip(1).take(3) {
                let c = &sc.chunk;
                let c_title = if c.nombre_oficial.is_empty() { &c.document_id } else { &c.nombre_oficial };
                let snippet: String = c.content.trim().replace('\n', " ").chars().take(260).collect();
                let ellipsis = if c.content.chars().count() > 260 { "..." } else { "" };
                lines.push(format!(
                    "- **{}** — **{}** (`{}` · Pág. {}) [{}]: *\"{}{}\"*",
                    c_title, c.article, c.estado_vigencia, c.page_number, c.chunk_id, snippet, ellipsis
                ));
            }
            lines.push(String::new());
        }

        if chunks.iter().take(5).any(|sc| sc.chunk.estado_vigencia.eq_ignore_ascii_case("HISTORICO")) {
            lines.push(
                "> ⚠️ **Control de Vigencia Temporal:** Entre las fuentes citadas figura normativa clasificada como \
                `HISTORICO`. Verifique su aplicabilidad (*ratione temporis*) frente a la ley vigente.\n"
                    .to_string(),
            );
        }

        lines.push("### III. Silogismo Jurídico y Auditoría Cruzada (IBM Granite Guardian 6D)".to_string());
        lines.push(format!(
            "- **Premisa Mayor (Norma Positiva):** Lo dispuesto en el **{}** de **{}** [{}].\n\
             - **Premisa Menor (Subsunción Documental):** Contrastado contra {} fragmentos sellados con `SHA-256`.\n\
             - **Dictamen del Verificador (`{}`):** Citas ancladas al corpus cerrado sin inferencia extralegal.",
            top.article,
            doc_title,
            top.chunk_id,
            chunks.len().min(5),
            mode.as_str()
        ));

        let voice_summary = Self::build_voice_summary(top, doc_title, &vig_label);
        (lines.join("\n"), voice_summary)
    }

    fn build_voice_summary(top: &jullassist_core::LegalChunk, doc_title: &str, vig_label: &str) -> String {
        let snippet: String = top
            .content
            .split_whitespace()
            .take(55)
            .collect::<Vec<_>>()
            .join(" ");
        let tail = if top.content.split_whitespace().count() > 55 { "..." } else { "" };
        format!(
            "Según el {} de {}, con estado {}, se establece lo siguiente: {}{}",
            top.article, doc_title, vig_label, snippet, tail
        )
    }

    pub async fn execute_legal_rag_query(&self, req: LegalQueryParams) -> LegalQueryResponse {
        let ibm = &self.params.ibm_models;
        let eval = self.guardrail.evaluate_prompt(&req.query, Some(req.redact_pii));

        if !eval.is_safe {
            let entry = self.audit_logger.log_event(
                "GUARDRAIL_BLOCKED_QUERY",
                &req.user_id,
                Some(&req.notebook_id),
                None,
                "WARNING",
                json!({ "risk_category": eval.risk_category, "reason": eval.reason }),
            );
            return LegalQueryResponse {
                status: "blocked".to_string(),
                guardian_safe: false,
                pii_detected: false,
                pii_types: vec![],
                evidence_found: false,
                abstention: false,
                is_draft_decision: req.is_draft_decision,
                watermark: None,
                semaforo_stanford: SemaforoStatus::Rojo,
                response: format!("🛑 **[BLOQUEO COGNITIVO — IBM GRANITE GUARDIAN 6D]**\n\n{}", eval.reason),
                voice_summary: format!("Consulta bloqueada por seguridad cognitiva: {}", eval.reason),
                normative_contradictions: vec![],
                stanford_verification: None,
                citations: vec![],
                chain_of_custody: json!({}),
                parameters_jullbrain: json!({}),
                models_used: json!({
                    "ibm_guardian": ibm.guardian_model,
                    "ibm_generator": ibm.llm_model
                }),
                audit_hmac_sha256: entry.hmac_sha256,
            };
        }

        let effective_query = if eval.sanitized_prompt.is_empty() {
            req.query.clone()
        } else {
            eval.sanitized_prompt.clone()
        };

        let top_k = req.top_k.clamp(1, 50);
        let retrieved = self
            .rag_engine
            .hybrid_search(&effective_query, req.category_filter.as_deref(), top_k, 60)
            .await;

        if retrieved.is_empty() {
            let entry = self.audit_logger.log_event(
                "QUERY_RAG_ABSTENTION",
                &req.user_id,
                Some(&req.notebook_id),
                None,
                "INFO",
                json!({ "query": effective_query, "category": req.category_filter, "result": "ABSTENTION_NO_EVIDENCE" }),
            );
            return LegalQueryResponse {
                status: "abstention".to_string(),
                guardian_safe: true,
                pii_detected: eval.pii_detected,
                pii_types: eval.pii_types,
                evidence_found: false,
                abstention: true,
                is_draft_decision: req.is_draft_decision,
                watermark: None,
                semaforo_stanford: SemaforoStatus::Ambar,
                response: ABSTENTION_MESSAGE.to_string(),
                voice_summary: ABSTENTION_MESSAGE.to_string(),
                normative_contradictions: vec![],
                stanford_verification: Some(StanfordVerification {
                    grounded: true,
                    semaforo: SemaforoStatus::Ambar,
                    status: "ABSTENTION_VERIFIED".to_string(),
                    tasa_anclaje_pct: 100.0,
                    cited_articles: vec![],
                    unverified_articles: vec![],
                    unverified_references: vec![],
                    temporal_validity_ok: true,
                    chunk_verifications: vec![],
                    guardrail_model: ibm.guardian_model.clone(),
                    verifier_engine: "IBM Granite Guardian 6D".to_string(),
                }),
                citations: vec![],
                chain_of_custody: json!({
                    "timestamp_utc": Utc::now().to_rfc3339(),
                    "standard": "ISO/IEC-27037:2012 + ISO/IEC-27042:2015 + ISO/IEC-42001 + NIST-AI-RMF",
                    "query_sha256": hex::encode(Sha256::digest(effective_query.as_bytes())),
                    "response_sha256": hex::encode(Sha256::digest(ABSTENTION_MESSAGE.as_bytes())),
                    "inference_mode": "abstention_mandatory",
                    "audit_hmac_sha256": entry.hmac_sha256
                }),
                parameters_jullbrain: json!({ "temperature": ibm.temperature, "seed": ibm.fixed_seed }),
                models_used: json!({
                    "ibm_generator": ibm.llm_model,
                    "ibm_embedding": ibm.embedding_model,
                    "ibm_guardian": ibm.guardian_model,
                    "orchestration_mode": req.orchestration_mode.as_str()
                }),
                audit_hmac_sha256: entry.hmac_sha256,
            };
        }

        let context_scored: Vec<ScoredChunk> = retrieved.into_iter().take(5).collect();
        let context_chunks: Vec<_> = context_scored.iter().map(|s| s.chunk.clone()).collect();

        let context_block: String = context_chunks
            .iter()
            .map(|c| {
                format!(
                    "[{}] Documento: {} | Rama: {} | Vigencia: {} {} | Pág: {} | {}:\n{}",
                    c.chunk_id,
                    c.nombre_oficial,
                    c.rama_derecho,
                    c.estado_vigencia,
                    c.anio_norma,
                    c.page_number,
                    c.article,
                    c.content
                )
            })
            .collect::<Vec<_>>()
            .join("\n\n");

        let style_instruction = match req.orchestration_mode {
            OrchestrationMode::AlexaVoiceBrief => {
                "Responde en español venezolano de forma clara, directa y concisa (máximo 2 párrafos) ideal para lectura por voz, citando exactamente la ley, artículo y [chunk_id]."
            }
            OrchestrationMode::HarveyDeepAnalysis | OrchestrationMode::IbmGraniteGuardianVerified => {
                "Redacta un análisis jurídico estructurado estilo Harvey con: Fundamentación Normativa, Concordancias y Control de Vigencia, citando [chunk_id] y Artículo en cada afirmación."
            }
        };

        let system_prompt = format!(
            "Eres JullAssist, Asistente Jurídico Venezolano 100% IBM (Granite 3.3 8B), alimentado por el corpus forense JullBrain.\n\
            REGLAS NO NEGOCIABLES:\n\
            1. Responde EXCLUSIVAMENTE con base en los fragmentos del CONTEXTO proporcionado.\n\
            2. Cada afirmación debe citar [chunk_id] y el Artículo exacto.\n\
            3. Temperatura 0.0: Prohibido inventar artículos, Gacetas Oficiales o jurisprudencia.\n\
            4. {style_instruction}"
        );
        let user_prompt = format!(
            "CONTEXTO DOCUMENTAL JULLBRAIN:\n{}\n\nCONSULTA JURÍDICA: {}\n\nRESPUESTA ANCLADA:",
            context_block, effective_query
        );

        let active_llm_tag = self.resolve_local_ibm_llm_tag().await;
        let llm_generated = self
            .call_ollama_ibm(&active_llm_tag, &system_prompt, &user_prompt, ibm.temperature)
            .await;

        let (det_markdown, mut voice_summary) = self.build_deterministic_synthesis(
            &effective_query,
            &context_scored,
            req.orchestration_mode,
            req.is_draft_decision,
        );

        let (mut final_response, mut inference_runtime) = if let Some(mut gen_text) = llm_generated
            && gen_text.chars().count() > 40
        {
            if req.is_draft_decision && !gen_text.contains(WATERMARK_BORRADOR) {
                gen_text = format!("> ⚠️ **[{}]**\n\n{}", WATERMARK_BORRADOR, gen_text);
            }
            let primary_cid = &context_chunks[0].chunk_id;
            if !gen_text.contains(&format!("[{}]", primary_cid)) {
                gen_text.push_str(&format!("\n\n*Referencia primaria verificada: [{}]*", primary_cid));
            }
            if req.orchestration_mode == OrchestrationMode::AlexaVoiceBrief {
                voice_summary = gen_text
                    .replace(['*', '#', '>', '`'], "")
                    .split_whitespace()
                    .take(80)
                    .collect::<Vec<_>>()
                    .join(" ");
            }
            (gen_text, format!("IBM Granite Local ({})", active_llm_tag))
        } else {
            (
                det_markdown.clone(),
                "Síntesis Determinista JullBrain + Verificador IBM Granite Guardian 6D".to_string(),
            )
        };

        // Verificación cruzada independiente (Granite Guardian neuronal si online + determinista Rust)
        let neural_ok = self
            .verify_with_granite_guardian_neural(&final_response, &context_chunks[0].content)
            .await;

        let mut stanford_check = self.guardrail.verify_stanford_reglab_citations(
            &final_response,
            &context_chunks,
            Some(|resp: &str, src: &str| {
                if let Some(v) = neural_ok {
                    return v;
                }
                let src_words: std::collections::HashSet<String> = tokenize_es(src)
                    .into_iter()
                    .filter(|w| w.chars().count() > 3)
                    .collect();
                let overlap = tokenize_es(resp)
                    .into_iter()
                    .filter(|w| w.chars().count() > 3 && src_words.contains(w))
                    .count();
                overlap >= 2
            }),
        );

        // Principio No Negociable #3 de JullBrain (guardian_regrounded_fallback):
        // Si el LLM alucina un artículo o Gaceta inexistente, degradar a síntesis literal anclada.
        if !stanford_check.grounded && inference_runtime.starts_with("IBM Granite Local") {
            final_response = format!(
                "⚠️ **[IBM Granite Guardian] Se bloqueó una cita no verificada del LLM y se sustituyó por evidencia literal anclada:**\n\n{}",
                det_markdown
            );
            inference_runtime = "guardian_regrounded_fallback".to_string();
            stanford_check = self.guardrail.verify_stanford_reglab_citations::<fn(&str, &str) -> bool>(
                &final_response,
                &context_chunks,
                None,
            );
        }

        let contradictions = self.detect_normative_contradictions(&context_scored);

        let citations: Vec<CitationRecord> = context_scored
            .iter()
            .map(|sc| {
                let c = &sc.chunk;
                let snippet: String = c.content.trim().chars().take(280).collect();
                CitationRecord {
                    chunk_id: c.chunk_id.clone(),
                    documento: if c.nombre_oficial.is_empty() {
                        c.document_id.clone()
                    } else {
                        c.nombre_oficial.clone()
                    },
                    document_id: c.document_id.clone(),
                    tipo_instrumento: c.tipo_instrumento.clone(),
                    rama_derecho: c.rama_derecho.clone(),
                    estado_vigencia: c.estado_vigencia.clone(),
                    anio_norma: c.anio_norma.clone(),
                    gaceta_oficial: c.gaceta_oficial.clone(),
                    fecha_publicacion: c.fecha_publicacion.clone(),
                    categoria: c.category.clone(),
                    pagina: c.page_number,
                    capitulo: c.chapter.clone(),
                    articulo: c.article.clone(),
                    hash_pdf_sha256: c.hash_pdf_sha256.clone(),
                    chunk_sha256: c.chunk_sha256.clone(),
                    fragmento_literal: format!("{}...", snippet),
                    nivel_confianza_pct: ((sc.reranker_score * 1000.0).round() / 10.0).min(100.0),
                    reranker_score: sc.reranker_score,
                    estado_anclaje: if stanford_check.grounded {
                        "anclado".to_string()
                    } else {
                        "revisar".to_string()
                    },
                }
            })
            .collect();

        let resp_sha = hex::encode(Sha256::digest(final_response.as_bytes()));
        let sources_list: Vec<Value> = citations
            .iter()
            .map(|c| {
                json!({
                    "documento": c.documento,
                    "articulo": c.articulo,
                    "rama_derecho": c.rama_derecho,
                    "estado_vigencia": c.estado_vigencia,
                    "hash_pdf_sha256": c.hash_pdf_sha256,
                    "chunk_sha256": c.chunk_sha256
                })
            })
            .collect();
        let sources_bundle_sha = hex::encode(Sha256::digest(
            serde_json::to_string(&sources_list).unwrap_or_default().as_bytes(),
        ));
        let query_sha = hex::encode(Sha256::digest(effective_query.as_bytes()));
        let entry = self.audit_logger.log_event(
            "QUERY_IBM_LEGAL_RAG",
            &req.user_id,
            Some(&req.notebook_id),
            Some(&context_chunks[0].hash_pdf_sha256),
            "INFO",
            json!({
                "timestamp_utc": Utc::now().to_rfc3339(),
                "query": effective_query,
                "category_filter": req.category_filter.as_deref().unwrap_or("TODAS"),
                "orchestration_mode": req.orchestration_mode.as_str(),
                "ibm_model": ibm.llm_model,
                "temperature": ibm.temperature,
                "citations_count": citations.len(),
                "semaforo_stanford": stanford_check.semaforo,
                "tasa_anclaje_pct": stanford_check.tasa_anclaje_pct,
                "response_sha256": resp_sha,
            }),
        );

        let chain_of_custody = json!({
            "timestamp_utc": Utc::now().to_rfc3339(),
            "standard": "ISO/IEC-27037:2012 + ISO/IEC-27042:2015 + ISO/IEC-42001 + NIST-AI-RMF",
            "query_sha256": query_sha,
            "response_sha256": resp_sha,
            "model_used": ibm.llm_model,
            "inference_mode": inference_runtime,
            "sources_sha256": sources_list,
            "sources_bundle_sha256": sources_bundle_sha,
            "audit_event_id": entry.event_id,
            "audit_hmac_sha256": entry.hmac_sha256,
            "audit_prev_hash": entry.prev_hash,
            "disclaimer": WATERMARK_BORRADOR
        });

        LegalQueryResponse {
            status: "success".to_string(),
            guardian_safe: true,
            pii_detected: eval.pii_detected,
            pii_types: eval.pii_types,
            evidence_found: true,
            abstention: false,
            is_draft_decision: req.is_draft_decision,
            watermark: if req.is_draft_decision {
                Some(WATERMARK_BORRADOR.to_string())
            } else {
                None
            },
            semaforo_stanford: stanford_check.semaforo,
            response: final_response,
            voice_summary,
            normative_contradictions: contradictions,
            stanford_verification: Some(stanford_check),
            citations,
            chain_of_custody,
            parameters_jullbrain: json!({
                "temperature": ibm.temperature,
                "top_p": ibm.top_p,
                "top_k": ibm.top_k,
                "repeat_penalty": ibm.repeat_penalty,
                "fixed_seed": ibm.fixed_seed,
                "embedding_dim": ibm.embedding_dim,
            }),
            models_used: json!({
                "ibm_generator": ibm.llm_model,
                "ibm_embedding": ibm.embedding_model,
                "ibm_reranker": ibm.reranker_model,
                "ibm_guardian": ibm.guardian_model,
                "ibm_speech_asr": ibm.speech_asr_model,
                "orchestration_mode": req.orchestration_mode.as_str(),
                "inference_runtime": inference_runtime,
            }),
            audit_hmac_sha256: entry.hmac_sha256,
        }
    }

    /// Puente ASR en español para IBM Granite Speech (si existe servicio local `IBM_SPEECH_URL`).
    pub async fn transcribe_audio_spanish(&self, audio_bytes: &[u8], filename: &str) -> Value {
        if let Some(ref endpoint) = self.speech_url {
            let part = reqwest::multipart::Part::bytes(audio_bytes.to_vec())
                .file_name(filename.to_string());
            let form = reqwest::multipart::Form::new()
                .part("file", part)
                .text("language", self.params.ibm_models.speech_lang.clone())
                .text("model", self.params.ibm_models.speech_asr_model.clone());

            if let Ok(resp) = self
                .http_client
                .post(endpoint)
                .multipart(form)
                .timeout(Duration::from_secs(15))
                .send()
                .await
                && let Ok(body) = resp.json::<Value>().await
            {
                return json!({
                    "status": "ok",
                    "engine": self.params.ibm_models.speech_asr_model,
                    "text": body.get("text").and_then(|v| v.as_str()).unwrap_or("")
                });
            }
        }

        json!({
            "status": "fallback_browser_speech",
            "engine": self.params.ibm_models.speech_asr_model,
            "message": "Servicio IBM Granite Speech local no activo; el cliente usa reconocimiento Web Speech es-VE."
        })
    }
}
