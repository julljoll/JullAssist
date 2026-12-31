#![forbid(unsafe_code)]

pub mod audit;
pub mod guardian;
pub mod vault;

pub use audit::{AuditChainIntegrity, AuditEntry, AuditLogger};
pub use guardian::{CognitiveGuardrail6D, PromptEvaluation};
pub use vault::{compute_file_sha256, seal_and_verify_model_vault, validate_pdf_magic_bytes, PdfValidation, VaultReport};
