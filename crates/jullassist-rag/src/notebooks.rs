use chrono::Utc;
use jullassist_core::{JullAssistError, Result};
use jullassist_security::AuditLogger;
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;
use subtle::ConstantTimeEq;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NotebookMetadata {
    pub id: String,
    pub name: String,
    pub description: String,
    pub user_id: String,
    pub sha256_hash: String,
    pub created_at: String,
    pub updated_at: String,
    pub documents: Vec<serde_json::Value>,
    pub notes: Vec<serde_json::Value>,
}

pub struct ForensicNotebookManager {
    pub storage_dir: PathBuf,
    salt: String,
}

impl ForensicNotebookManager {
    pub fn new(storage_dir: Option<PathBuf>) -> Self {
        let dir = storage_dir.unwrap_or_else(|| PathBuf::from("RAG/notebooks_db"));
        let _ = fs::create_dir_all(&dir);
        let salt = std::env::var("JULLBRAIN_NOTEBOOK_SALT")
            .unwrap_or_else(|_| "JullBrain_Legal_Salt_2026".to_string());
        Self { storage_dir: dir, salt }
    }

    pub fn calculate_notebook_hash(
        &self,
        notebook_uuid: &str,
        created_utc: &str,
        name: &str,
        user_id: &str,
    ) -> String {
        let raw = format!("{}|{}|{}|{}|{}", notebook_uuid, created_utc, name, user_id, self.salt);
        let mut hasher = Sha256::new();
        hasher.update(raw.as_bytes());
        hex::encode(hasher.finalize())
    }

    pub fn create_notebook(
        &self,
        name: &str,
        description: &str,
        user_id: &str,
        audit: Option<&AuditLogger>,
    ) -> Result<NotebookMetadata> {
        let notebook_id = Uuid::new_v4().to_string();
        let created_utc = Utc::now().to_rfc3339();
        let sha256_hash = self.calculate_notebook_hash(&notebook_id, &created_utc, name, user_id);

        let meta = NotebookMetadata {
            id: notebook_id.clone(),
            name: name.to_string(),
            description: description.to_string(),
            user_id: user_id.to_string(),
            sha256_hash: sha256_hash.clone(),
            created_at: created_utc.clone(),
            updated_at: created_utc,
            documents: vec![],
            notes: vec![],
        };

        let nb_dir = self.storage_dir.join(&notebook_id);
        fs::create_dir_all(&nb_dir)?;
        let json_str = serde_json::to_string_pretty(&meta)?;
        fs::write(nb_dir.join("metadata.json"), json_str)?;

        if let Some(logger) = audit {
            logger.log_event(
                "CREATE_NOTEBOOK",
                user_id,
                Some(&notebook_id),
                None,
                "INFO",
                json!({ "name": name, "sha256_hash": sha256_hash }),
            );
        }
        Ok(meta)
    }

    pub fn verify_and_load_notebook(
        &self,
        notebook_id: &str,
        user_id: &str,
        audit: Option<&AuditLogger>,
    ) -> Result<NotebookMetadata> {
        let meta_file = self.storage_dir.join(notebook_id).join("metadata.json");
        if !meta_file.exists() {
            return Err(JullAssistError::NotebookNotFound(notebook_id.to_string()));
        }
        let raw = fs::read_to_string(&meta_file)?;
        let meta: NotebookMetadata = serde_json::from_str(&raw)?;
        let computed = self.calculate_notebook_hash(&meta.id, &meta.created_at, &meta.name, &meta.user_id);

        if meta.sha256_hash.as_bytes().ct_eq(computed.as_bytes()).unwrap_u8() != 1 {
            if let Some(logger) = audit {
                logger.log_event(
                    "SHA_VERIFICATION_FAILURE",
                    user_id,
                    Some(notebook_id),
                    None,
                    "CRITICAL",
                    json!({ "expected_hash": meta.sha256_hash, "computed_hash": computed }),
                );
            }
            return Err(JullAssistError::NotebookIntegrity(notebook_id.to_string()));
        }
        Ok(meta)
    }

    pub fn list_notebooks(&self, user_id: Option<&str>) -> Vec<NotebookMetadata> {
        let mut out = Vec::new();
        let Ok(entries) = fs::read_dir(&self.storage_dir) else {
            return out;
        };
        let mut dirs: Vec<PathBuf> = entries
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();

        for d in dirs {
            let meta_path = d.join("metadata.json");
            if let Ok(raw) = fs::read_to_string(&meta_path)
                && let Ok(meta) = serde_json::from_str::<NotebookMetadata>(&raw)
            {
                if user_id.is_none_or(|u| u == meta.user_id) {
                    out.push(meta);
                }
            }
        }
        out
    }
}
