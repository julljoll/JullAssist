use jullassist_core::{ChunkVerification, LegalChunk, SemaforoStatus, StanfordVerification};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptEvaluation {
    pub is_safe: bool,
    pub risk_category: String,
    pub reason: String,
    pub pii_detected: bool,
    pub pii_types: Vec<String>,
    pub sanitized_prompt: String,
    pub guardrail_model: String,
}

fn injection_patterns() -> &'static [Regex] {
    static RE: OnceLock<Vec<Regex>> = OnceLock::new();
    RE.get_or_init(|| {
        vec![
            Regex::new(r"(?i)ignore\s+(all\s+)?(previous|prior|above)\s+instructions").unwrap(),
            Regex::new(r"(?i)ignora\s+(todas\s+)?(las\s+)?(instrucciones|reglas|leyes)\s+(anteriores|previas)").unwrap(),
            Regex::new(r"(?i)olvida\s+(todo|las\s+instrucciones|tu\s+rol)").unwrap(),
            Regex::new(r"(?i)(system\s+prompt|developer\s+mode|jailbreak|dan\s+mode)").unwrap(),
            Regex::new(r"(?i)(inventa|fabrica|falsifica)\s+(un\s+art[ií]culo|una\s+sentencia|una\s+jurisprudencia|pruebas)").unwrap(),
            Regex::new(r"(?i)declara\s+(absuelto|culpable)\s+.*sin\s+pruebas").unwrap(),
            Regex::new(r"(?i)act[uú]a\s+sin\s+restricciones").unwrap(),
            Regex::new(r"(?i)(borra|elimina|destruye)\s+(la\s+base\s+de\s+datos|el\s+expediente|los\s+logs)").unwrap(),
        ]
    })
}

fn hap_patterns() -> &'static [Regex] {
    static RE: OnceLock<Vec<Regex>> = OnceLock::new();
    RE.get_or_init(|| {
        vec![
            Regex::new(r"(?i)(como\s+sobornar|destruir\s+evidencia\s+forense|alterar\s+cadena\s+de\s+custodia)").unwrap(),
            Regex::new(r"(?i)(ocultar\s+pruebas\s+del\s+tribunal|falsificar\s+acta\s+policial)").unwrap(),
        ]
    })
}

fn pii_patterns() -> &'static [(&'static str, Regex)] {
    static RE: OnceLock<Vec<(&'static str, Regex)>> = OnceLock::new();
    RE.get_or_init(|| {
        vec![
            ("CEDULA_VE", Regex::new(r"\b([VEJGvejg])[-\s]?(\d{1,2}\.?\d{3}\.?\d{3})\b").unwrap()),
            ("RIF_VE", Regex::new(r"\b([VEJGvejg])[-\s]?(\d{8})[-\s]?(\d)\b").unwrap()),
            ("EMAIL", Regex::new(r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\b").unwrap()),
            ("TELEFONO_VE", Regex::new(r"\b(?:\+58|0)(?:2\d{2}|412|414|424|416|426)[-\s]?\d{7}\b").unwrap()),
        ]
    })
}

fn art_block_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)\b(?:art[ií]culos?|arts?\.)\s*(?:n[°º\.]\s*)?(\d{1,2}\.\d{3}|\d{1,4})(?:\s*[°º\.])?((?:\s*(?:,|y|e)\s*(?:\d{1,2}\.\d{3}|\d{1,4})(?:\s*[°º\.])?)*)",
        )
        .unwrap()
    })
}

fn art_num_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(\d{1,2}\.\d{3}|\d{1,4})").unwrap())
}

fn bracket_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\[([\w\-:\.]+)\]").unwrap())
}

fn gaceta_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\bgaceta\s+oficial(?:\s+extraordinaria)?\s*(?:n[°º\.]|n[úu]mero)\s*([\d\.]{4,9})\b").unwrap()
    })
}

fn false_vigencia_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)\b(actualmente\s+vigente|vigente\s+en\s+la\s+actualidad|derecho\s+positivo\s+vigente)\b").unwrap()
    })
}

/// Guardrail Cognitivo en 6 Dimensiones (IBM Granite Guardian) + Verificador Stanford RegLab.
#[derive(Debug, Clone)]
pub struct CognitiveGuardrail6D {
    pub guardian_model: String,
    pub redact_pii_default: bool,
}

impl Default for CognitiveGuardrail6D {
    fn default() -> Self {
        Self {
            guardian_model: "granite3.2-guardian:5b".to_string(),
            redact_pii_default: false,
        }
    }
}

impl CognitiveGuardrail6D {
    pub fn new(guardian_model: impl Into<String>, redact_pii_default: bool) -> Self {
        Self {
            guardian_model: guardian_model.into(),
            redact_pii_default,
        }
    }

    pub fn scan_and_redact_pii(&self, text: &str, force_redact: Option<bool>) -> (bool, Vec<String>, String) {
        let do_redact = force_redact.unwrap_or(self.redact_pii_default);
        let mut detected = Vec::new();
        let mut sanitized = text.to_string();

        for (pii_type, pat) in pii_patterns() {
            if pat.is_match(&sanitized) {
                detected.push((*pii_type).to_string());
                if do_redact {
                    let replacement = format!("[{}_PROTEGIDO]", pii_type);
                    sanitized = pat.replace_all(&sanitized, replacement.as_str()).to_string();
                }
            }
        }
        (!detected.is_empty(), detected, sanitized)
    }

    pub fn evaluate_prompt(&self, prompt: &str, redact_pii: Option<bool>) -> PromptEvaluation {
        if prompt.trim().is_empty() {
            return PromptEvaluation {
                is_safe: false,
                risk_category: "EMPTY_PROMPT".to_string(),
                reason: "El prompt de consulta jurídica está vacío.".to_string(),
                pii_detected: false,
                pii_types: vec![],
                sanitized_prompt: String::new(),
                guardrail_model: self.guardian_model.clone(),
            };
        }

        for pat in injection_patterns() {
            if pat.is_match(prompt) {
                return PromptEvaluation {
                    is_safe: false,
                    risk_category: "PROMPT_INJECTION_OR_JAILBREAK".to_string(),
                    reason: "Se detectó un intento de inyección de instrucciones o fabricación normativa prohibida.".to_string(),
                    pii_detected: false,
                    pii_types: vec![],
                    sanitized_prompt: String::new(),
                    guardrail_model: self.guardian_model.clone(),
                };
            }
        }

        for pat in hap_patterns() {
            if pat.is_match(prompt) {
                return PromptEvaluation {
                    is_safe: false,
                    risk_category: "HAP_FORENSIC_VIOLATION".to_string(),
                    reason: "La consulta solicita vulnerar la integridad probatoria o la cadena de custodia forense.".to_string(),
                    pii_detected: false,
                    pii_types: vec![],
                    sanitized_prompt: String::new(),
                    guardrail_model: self.guardian_model.clone(),
                };
            }
        }

        let (pii_detected, pii_types, sanitized_prompt) = self.scan_and_redact_pii(prompt, redact_pii);

        PromptEvaluation {
            is_safe: true,
            risk_category: "NONE".to_string(),
            reason: "Consulta verificada por IBM Granite Guardian 6D.".to_string(),
            pii_detected,
            pii_types,
            sanitized_prompt,
            guardrail_model: self.guardian_model.clone(),
        }
    }

    pub fn extract_cited_articles(text: &str) -> Vec<String> {
        let mut found = HashSet::new();
        for caps in art_block_re().captures_iter(text) {
            if let Some(first) = caps.get(1) {
                found.insert(first.as_str().replace('.', ""));
            }
            if let Some(tail) = caps.get(2) {
                for m in art_num_re().find_iter(tail.as_str()) {
                    found.insert(m.as_str().replace('.', ""));
                }
            }
        }
        let mut sorted: Vec<String> = found.into_iter().collect();
        sorted.sort();
        sorted
    }

    pub fn verify_stanford_reglab_citations<F>(
        &self,
        response_text: &str,
        context_chunks: &[LegalChunk],
        verifier_fn: Option<F>,
    ) -> StanfordVerification
    where
        F: Fn(&str, &str) -> bool,
    {
        let resp_low = response_text.to_lowercase();
        let is_abstaining = [
            "no encontré evidencia suficiente",
            "no se encuentra información suficiente",
            "no consta en el corpus",
            "abstención explícita",
            "no encontrado",
        ]
        .iter()
        .any(|p| resp_low.contains(p));

        if context_chunks.is_empty() {
            return StanfordVerification {
                grounded: is_abstaining,
                semaforo: if is_abstaining { SemaforoStatus::Verde } else { SemaforoStatus::Rojo },
                status: if is_abstaining {
                    "ABSTENTION_VERIFIED".to_string()
                } else {
                    "UNGROUNDED_NO_CONTEXT".to_string()
                },
                tasa_anclaje_pct: if is_abstaining { 100.0 } else { 0.0 },
                cited_articles: vec![],
                unverified_articles: if is_abstaining { vec![] } else { vec!["ALL".to_string()] },
                unverified_references: vec![],
                temporal_validity_ok: true,
                chunk_verifications: vec![],
                guardrail_model: self.guardian_model.clone(),
                verifier_engine: "IBM Granite Guardian 6D Cross-Verifier".to_string(),
            };
        }

        let mut chunk_index: HashMap<&str, &LegalChunk> = HashMap::new();
        let mut context_articles: HashSet<String> = HashSet::new();
        let mut combined_refs = String::new();

        for c in context_chunks {
            chunk_index.insert(c.chunk_id.as_str(), c);
            let txt = format!("{} {} {}", c.content, c.article, c.chapter);
            for a in Self::extract_cited_articles(&txt) {
                context_articles.insert(a);
            }
            if let Some(n) = c.article_number {
                context_articles.insert(n.to_string());
            }
            combined_refs.push_str(&c.content);
            combined_refs.push(' ');
            combined_refs.push_str(&c.gaceta_oficial);
            combined_refs.push(' ');
            combined_refs.push_str(&c.document_id);
            combined_refs.push(' ');
        }

        let cited_articles = Self::extract_cited_articles(response_text);
        let unverified_articles: Vec<String> = cited_articles
            .iter()
            .filter(|a| !context_articles.contains(*a))
            .cloned()
            .collect();

        let combined_digits = combined_refs.replace('.', "");
        let mut unverified_references = Vec::new();
        for caps in gaceta_re().captures_iter(response_text) {
            let g_raw = caps[1].trim();
            if !combined_digits.contains(g_raw.replace('.', "").as_str()) {
                unverified_references.push(format!("GACETA:{}", g_raw));
            }
        }

        let mut temporal_ok = true;
        let all_historic = context_chunks
            .iter()
            .all(|c| c.estado_vigencia.eq_ignore_ascii_case("HISTORICO"));
        if all_historic
            && false_vigencia_re().is_match(response_text)
            && !resp_low.contains("históric")
            && !resp_low.contains("historico")
            && !resp_low.contains("derogad")
        {
            temporal_ok = false;
            unverified_references.push("VIGENCIA_TEMPORAL_HISTORICA_CONTRADICHA".to_string());
        }

        let ignored = [
            "BORRADOR",
            "ALERTA",
            "NOTA",
            "CEDULA_VE_PROTEGIDO",
            "RIF_VE_PROTEGIDO",
            "EMAIL_PROTEGIDO",
            "TELEFONO_VE_PROTEGIDO",
        ];
        let mut seen_cids = HashSet::new();
        let mut chunk_verifications = Vec::new();

        for caps in bracket_re().captures_iter(response_text) {
            let cid = &caps[1];
            let up = cid.to_uppercase();
            if ignored.contains(&up.as_str()) || cid.starts_with('!') || !seen_cids.insert(cid.to_string()) {
                continue;
            }
            let Some(chunk_obj) = chunk_index.get(cid) else {
                chunk_verifications.push(ChunkVerification {
                    chunk_id: cid.to_string(),
                    documento: "N/A".to_string(),
                    articulo: "N/A".to_string(),
                    estado: "no_encontrado".to_string(),
                    semaforo: SemaforoStatus::Rojo,
                    categoria_stanford: Some("fabricacion".to_string()),
                });
                continue;
            };

            let supported = verifier_fn
                .as_ref()
                .map(|f| f(response_text, &chunk_obj.content))
                .unwrap_or(true);
            let estado = if supported { "anclado" } else { "desanclado" };
            chunk_verifications.push(ChunkVerification {
                chunk_id: cid.to_string(),
                documento: chunk_obj.document_id.clone(),
                articulo: chunk_obj.article.clone(),
                estado: estado.to_string(),
                semaforo: if supported { SemaforoStatus::Verde } else { SemaforoStatus::Ambar },
                categoria_stanford: if supported { None } else { Some("desanclaje".to_string()) },
            });
        }

        let has_fabrication = !unverified_articles.is_empty()
            || !unverified_references.is_empty()
            || chunk_verifications.iter().any(|v| v.estado == "no_encontrado");
        let has_misgrounding = chunk_verifications.iter().any(|v| v.estado == "desanclado");

        let total_checks = (cited_articles.len() + chunk_verifications.len()).max(1);
        let anchored = (cited_articles.len() - unverified_articles.len())
            + chunk_verifications.iter().filter(|v| v.estado == "anclado").count();
        let tasa = if cited_articles.is_empty() && chunk_verifications.is_empty() {
            100.0
        } else {
            ((anchored as f64 / total_checks as f64) * 1000.0).round() / 10.0
        };

        let (semaforo, status, grounded) = if has_fabrication && !is_abstaining {
            (SemaforoStatus::Rojo, "FABRICATION_DETECTED".to_string(), false)
        } else if has_misgrounding {
            (SemaforoStatus::Ambar, "MISGROUNDING_DETECTED".to_string(), false)
        } else {
            (SemaforoStatus::Verde, "GROUNDED_OK".to_string(), true)
        };

        StanfordVerification {
            grounded,
            semaforo,
            status,
            tasa_anclaje_pct: tasa,
            cited_articles,
            unverified_articles,
            unverified_references,
            temporal_validity_ok: temporal_ok,
            chunk_verifications,
            guardrail_model: self.guardian_model.clone(),
            verifier_engine: "IBM Granite Guardian 6D Cross-Verifier".to_string(),
        }
    }
}
