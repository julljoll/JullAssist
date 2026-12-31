use thiserror::Error;

#[derive(Debug, Error)]
pub enum JullAssistError {
    #[error("Error de configuración o modelo no autorizado (solo tecnología IBM): {0}")]
    UnauthorizedModel(String),

    #[error("Temperatura jurídica inválida ({0}): debe estar estrictamente en [0.0, 0.1]")]
    InvalidTemperature(f64),

    #[error("Error de integridad criptográfica SHA-256 en expediente {0}")]
    NotebookIntegrity(String),

    #[error("Expediente jurídico no encontrado: {0}")]
    NotebookNotFound(String),

    #[error("Error de entrada/salida: {0}")]
    Io(#[from] std::io::Error),

    #[error("Error de serialización JSON: {0}")]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, JullAssistError>;
