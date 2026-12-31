#![forbid(unsafe_code)]

pub mod config;
pub mod error;
pub mod models;

pub use config::{
    EffectiveParameters, IbmModelsConfig, JullAssistConfig, is_ibm_model_allowed,
    validate_ibm_model, validate_temperature, JULLBRAIN_COMPAT_VERSION, JULLASSIST_VERSION,
};
pub use error::{JullAssistError, Result};
pub use models::{
    ChunkVerification, CitationRecord, CorpusInventory, LegalChunk, OrchestrationMode,
    ScoredChunk, SemaforoStatus, StanfordVerification,
};
