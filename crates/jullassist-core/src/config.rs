use crate::error::{JullAssistError, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const JULLASSIST_VERSION: &str = "2.0.0";
pub const JULLBRAIN_COMPAT_VERSION: &str = "1.0.0";

const IBM_MODEL_PREFIXES: &[&str] = &[
    "ibm-granite/",
    "ibm/granite",
    "granite3",
    "granite4",
    "granite:",
    "granite-embedding",
    "granite-guardian",
    "granite-docling",
    "granite-speech",
];

/// Valida que el modelo pertenezca exclusivamente al ecosistema oficial de IBM Granite/Docling.
pub fn is_ibm_model_allowed(model_name: &str) -> bool {
    let normalized = model_name.trim().to_lowercase();
    if normalized.is_empty() {
        return false;
    }
    IBM_MODEL_PREFIXES.iter().any(|p| normalized.starts_with(p))
}

/// Exige que el modelo pertenezca exclusivamente al ecosistema oficial de IBM.
pub fn validate_ibm_model(model_name: &str) -> Result<()> {
    if !is_ibm_model_allowed(model_name) {
        return Err(JullAssistError::UnauthorizedModel(model_name.to_string()));
    }
    Ok(())
}

/// Exige temperatura jurídica determinista en [0.0, 0.1].
pub fn validate_temperature(temp: f64) -> Result<f64> {
    if !(0.0..=0.1).contains(&temp) {
        return Err(JullAssistError::InvalidTemperature(temp));
    }
    Ok(temp)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IbmModelsConfig {
    pub provider: String,
    pub strict_ibm_only: bool,
    pub llm_model: String,
    pub ollama_llm_tag: String,
    pub embedding_model: String,
    #[serde(default = "default_ollama_emb_tag")]
    pub ollama_embedding_tag: String,
    pub embedding_dim: usize,
    pub reranker_model: String,
    pub guardian_enabled: bool,
    pub guardian_model: String,
    pub ollama_guardian_tag: String,
    pub guardian_confidence_threshold: f64,
    pub speech_asr_model: String,
    pub speech_lang: String,
    pub temperature: f64,
    pub top_p: f64,
    pub top_k: usize,
    pub repeat_penalty: f64,
    pub fixed_seed: u64,
    pub context_window: usize,
}

impl Default for IbmModelsConfig {
    fn default() -> Self {
        Self {
            provider: "IBM".to_string(),
            strict_ibm_only: true,
            llm_model: "ibm-granite/granite-3.3-8b-instruct-GGUF".to_string(),
            ollama_llm_tag: "granite3.3:8b".to_string(),
            embedding_model: "ibm-granite/granite-embedding-311m-multilingual-r2".to_string(),
            ollama_embedding_tag: default_ollama_emb_tag(),
            embedding_dim: 768,
            reranker_model: "ibm-granite/granite-embedding-reranker-english-r2".to_string(),
            guardian_enabled: true,
            guardian_model: "ibm-granite/granite-guardian-3.2-5b".to_string(),
            ollama_guardian_tag: "granite3.2-guardian:5b".to_string(),
            guardian_confidence_threshold: 0.85,
            speech_asr_model: "ibm-granite/granite-speech-5.0-2b".to_string(),
            speech_lang: "es".to_string(),
            temperature: 0.0,
            top_p: 0.05,
            top_k: 20,
            repeat_penalty: 1.15,
            fixed_seed: 42,
            context_window: 128000,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct JullAssistConfig {
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default = "default_min_chars")]
    pub min_article_chars: usize,
    #[serde(default)]
    pub modelos_ibm: IbmModelsConfig,
}

fn default_ollama_emb_tag() -> String {
    "granite-embedding:278m".to_string()
}

fn default_version() -> String {
    JULLASSIST_VERSION.to_string()
}

fn default_min_chars() -> usize {
    50
}

impl JullAssistConfig {
    pub fn load_from_path(path: &Path) -> Self {
        if let Ok(raw) = std::fs::read_to_string(path)
            && let Ok(cfg) = serde_json::from_str::<Self>(&raw)
        {
            return cfg;
        }
        Self::default()
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectiveParameters {
    pub jullbrain_version: String,
    pub jullassist_version: String,
    pub rag_directory: String,
    pub min_article_chars: usize,
    pub ibm_models: IbmModelsConfig,
}
