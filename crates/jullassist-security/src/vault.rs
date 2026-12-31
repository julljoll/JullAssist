use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::Read;
use std::path::Path;
use subtle::ConstantTimeEq;
use walkdir::WalkDir;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PdfValidation {
    pub valid: bool,
    pub reason: String,
    pub size_bytes: usize,
    pub sha256: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaultReport {
    pub valid: bool,
    pub status: String,
    pub total_artifacts: usize,
    pub tampered_files: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct VaultManifest {
    sealed_at_utc: String,
    vault_directory: String,
    standard: String,
    total_artifacts: usize,
    artifacts_sha256: BTreeMap<String, String>,
}

pub fn compute_file_sha256(path: &Path) -> std::io::Result<String> {
    let mut file = fs::File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 65536];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hex::encode(hasher.finalize()))
}

pub fn validate_pdf_magic_bytes(bytes: &[u8]) -> PdfValidation {
    if bytes.len() < 64 {
        return PdfValidation {
            valid: false,
            reason: "FILE_TOO_SMALL".to_string(),
            size_bytes: bytes.len(),
            sha256: None,
        };
    }
    let head_len = bytes.len().min(1024);
    if !bytes[..head_len].windows(5).any(|w| w == b"%PDF-") {
        return PdfValidation {
            valid: false,
            reason: "INVALID_PDF_MAGIC_BYTES".to_string(),
            size_bytes: bytes.len(),
            sha256: None,
        };
    }
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    PdfValidation {
        valid: true,
        reason: "VALID_PDF_SIGNATURE".to_string(),
        size_bytes: bytes.len(),
        sha256: Some(hex::encode(hasher.finalize())),
    }
}

pub fn seal_and_verify_model_vault(vault_dir: &Path, update_seal: bool) -> VaultReport {
    let _ = fs::create_dir_all(vault_dir);
    let manifest_path = vault_dir.join("vault_manifest_sha256.json");
    let exts = ["safetensors", "bin", "gguf", "onnx", "pt", "pth", "json"];
    let mut current_files = BTreeMap::new();

    for entry in WalkDir::new(vault_dir).into_iter().flatten() {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let fname = p.file_name().and_then(|s| s.to_str()).unwrap_or("");
        if fname == "vault_manifest_sha256.json" || fname == ".gitkeep" {
            continue;
        }
        let ext = p.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
        if exts.contains(&ext.as_str())
            && let Ok(rel) = p.strip_prefix(vault_dir)
            && let Ok(hash) = compute_file_sha256(p)
        {
            current_files.insert(rel.to_string_lossy().replace('\\', "/"), hash);
        }
    }

    if update_seal || !manifest_path.exists() {
        let manifest = VaultManifest {
            sealed_at_utc: Utc::now().to_rfc3339(),
            vault_directory: vault_dir.display().to_string(),
            standard: "NIST-AI-RMF-1.0 / IBM-Zero-Trust-Model-Vault".to_string(),
            total_artifacts: current_files.len(),
            artifacts_sha256: current_files,
        };
        if let Ok(json_str) = serde_json::to_string_pretty(&manifest) {
            let _ = fs::write(&manifest_path, json_str);
        }
        return VaultReport {
            valid: true,
            status: "VAULT_SEALED".to_string(),
            total_artifacts: manifest.total_artifacts,
            tampered_files: vec![],
        };
    }

    let Ok(raw) = fs::read_to_string(&manifest_path) else {
        return VaultReport {
            valid: false,
            status: "MANIFEST_CORRUPTED".to_string(),
            total_artifacts: current_files.len(),
            tampered_files: vec![],
        };
    };
    let Ok(saved) = serde_json::from_str::<VaultManifest>(&raw) else {
        return VaultReport {
            valid: false,
            status: "MANIFEST_CORRUPTED".to_string(),
            total_artifacts: current_files.len(),
            tampered_files: vec![],
        };
    };

    let mut tampered = Vec::new();
    for (rel, expected) in &saved.artifacts_sha256 {
        match current_files.get(rel) {
            Some(actual) if actual.as_bytes().ct_eq(expected.as_bytes()).unwrap_u8() == 1 => {}
            _ => tampered.push(rel.clone()),
        }
    }
    for rel in current_files.keys() {
        if !saved.artifacts_sha256.contains_key(rel) {
            tampered.push(rel.clone());
        }
    }

    VaultReport {
        valid: tampered.is_empty(),
        status: if tampered.is_empty() {
            "VAULT_VERIFIED".to_string()
        } else {
            "MODEL_TAMPERING_DETECTED".to_string()
        },
        total_artifacts: current_files.len(),
        tampered_files: tampered,
    }
}
