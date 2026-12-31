use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub enum SemaforoStatus {
    Verde,
    Ambar,
    Rojo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrchestrationMode {
    IbmGraniteGuardianVerified,
    HarveyDeepAnalysis,
    AlexaVoiceBrief,
}

impl Default for OrchestrationMode {
    fn default() -> Self {
        Self::IbmGraniteGuardianVerified
    }
}

impl OrchestrationMode {
    pub fn from_str_loose(s: &str) -> Self {
        match s.trim().to_lowercase().as_str() {
            "harvey_deep_analysis" | "harvey" => Self::HarveyDeepAnalysis,
            "alexa_voice_brief" | "alexa" | "voice" => Self::AlexaVoiceBrief,
            _ => Self::IbmGraniteGuardianVerified,
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::IbmGraniteGuardianVerified => "ibm_granite_guardian_verified",
            Self::HarveyDeepAnalysis => "harvey_deep_analysis",
            Self::AlexaVoiceBrief => "alexa_voice_brief",
        }
    }
}

/// Fragmento normativo o de expediente normalizado desde JullBrain/RAG.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LegalChunk {
    pub id: String,
    pub chunk_id: String,
    pub document_id: String,
    pub nombre_oficial: String,
    pub tipo_instrumento: String,
    pub rama_derecho: String,
    pub estado_vigencia: String,
    pub anio_norma: String,
    pub gaceta_oficial: String,
    pub fecha_publicacion: String,
    pub category: String,
    pub chapter: String,
    pub article: String,
    pub article_number: Option<u32>,
    pub clause: String,
    pub page_number: u32,
    pub bbox: Option<serde_json::Value>,
    pub content: String,
    pub hash_pdf_sha256: String,
    pub chunk_sha256: String,
    pub doc_tags: Vec<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub embedding: Option<Vec<f32>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoredChunk {
    pub chunk: LegalChunk,
    pub bm25_score: f64,
    pub vector_score: f64,
    pub rrf_score: f64,
    pub reranker_score: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorpusInventory {
    pub rag_dir: String,
    pub connected: bool,
    pub markdown_documents_count: usize,
    pub chunk_files_count: usize,
    pub categories: HashMap<String, usize>,
    pub notebooks_count: usize,
    pub model_vault_exists: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CitationRecord {
    pub chunk_id: String,
    pub documento: String,
    pub document_id: String,
    pub tipo_instrumento: String,
    pub rama_derecho: String,
    pub estado_vigencia: String,
    pub anio_norma: String,
    pub gaceta_oficial: String,
    pub fecha_publicacion: String,
    pub categoria: String,
    pub pagina: u32,
    pub capitulo: String,
    pub articulo: String,
    pub hash_pdf_sha256: String,
    pub chunk_sha256: String,
    pub fragmento_literal: String,
    pub nivel_confianza_pct: f64,
    pub reranker_score: f64,
    pub estado_anclaje: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChunkVerification {
    pub chunk_id: String,
    pub documento: String,
    pub articulo: String,
    pub estado: String,
    pub semaforo: SemaforoStatus,
    pub categoria_stanford: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StanfordVerification {
    pub grounded: bool,
    pub semaforo: SemaforoStatus,
    pub status: String,
    pub tasa_anclaje_pct: f64,
    pub cited_articles: Vec<String>,
    pub unverified_articles: Vec<String>,
    pub unverified_references: Vec<String>,
    pub temporal_validity_ok: bool,
    pub chunk_verifications: Vec<ChunkVerification>,
    pub guardrail_model: String,
    pub verifier_engine: String,
}
