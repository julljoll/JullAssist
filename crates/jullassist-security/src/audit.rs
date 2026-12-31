use chrono::Utc;
use hmac::{Hmac, Mac};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use sha2::Sha256;
use std::collections::BTreeMap;
use std::fs::{self, OpenOptions};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use subtle::ConstantTimeEq;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;
const GENESIS_HASH: &str = "0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub event_id: String,
    pub timestamp_utc: String,
    pub event_type: String,
    pub severity: String,
    pub actor: String,
    pub user_id: String,
    pub notebook_id: Option<String>,
    pub document_sha256: Option<String>,
    pub details: Value,
    pub prev_hash: String,
    pub standard: String,
    pub hmac_sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditChainIntegrity {
    pub valid: bool,
    pub total_events: usize,
    pub corrupted_events: Vec<usize>,
    pub broken_links: Vec<usize>,
    pub last_chain_hash: String,
    pub status: String,
}

pub struct AuditLogger {
    pub log_file: PathBuf,
    secret_bytes: Vec<u8>,
    last_hash: Mutex<String>,
}

impl AuditLogger {
    pub fn new(log_dir: Option<PathBuf>, secret_key: Option<String>) -> Self {
        let dir = log_dir
            .or_else(|| std::env::var("JULLASSIST_LOG_DIR").ok().map(PathBuf::from))
            .unwrap_or_else(|| PathBuf::from("logs"));
        let _ = fs::create_dir_all(&dir);
        let log_file = dir.join("audit_forensic.jsonl");

        let raw_secret = secret_key
            .or_else(|| std::env::var("JULLBRAIN_AUDIT_SECRET").ok())
            .unwrap_or_else(|| "JULLBRAIN-IBM-FORENSIC-ZERO-TRUST-KEY-2026".to_string());

        let recovered = Self::recover_last_hash(&log_file);
        Self {
            log_file,
            secret_bytes: raw_secret.into_bytes(),
            last_hash: Mutex::new(recovered),
        }
    }

    fn recover_last_hash(log_file: &Path) -> String {
        let Ok(file) = fs::File::open(log_file) else {
            return GENESIS_HASH.to_string();
        };
        let reader = BufReader::new(file);
        let mut last = GENESIS_HASH.to_string();
        for line in reader.lines().map_while(Result::ok) {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Ok(val) = serde_json::from_str::<Value>(trimmed)
                && let Some(sig) = val
                    .get("hmac_sha256")
                    .or_else(|| val.get("signature_hash"))
                    .and_then(|v| v.as_str())
            {
                last = sig.to_string();
            }
        }
        last
    }

    fn canonicalize_value(val: &Value) -> Value {
        match val {
            Value::Object(map) => {
                let mut btree = BTreeMap::new();
                for (k, v) in map {
                    if k == "hmac_sha256" || k == "signature_hash" {
                        continue;
                    }
                    btree.insert(k.clone(), Self::canonicalize_value(v));
                }
                let mut out = Map::new();
                for (k, v) in btree {
                    out.insert(k, v);
                }
                Value::Object(out)
            }
            Value::Array(arr) => Value::Array(arr.iter().map(Self::canonicalize_value).collect()),
            other => other.clone(),
        }
    }

    fn compute_hmac(&self, payload: &Value) -> String {
        let canonical = Self::canonicalize_value(payload);
        let bytes = serde_json::to_vec(&canonical).unwrap_or_default();
        let mut mac = HmacSha256::new_from_slice(&self.secret_bytes).expect("HMAC key");
        mac.update(&bytes);
        hex::encode(mac.finalize().into_bytes())
    }

    pub fn log_event(
        &self,
        event_type: &str,
        user_id: &str,
        notebook_id: Option<&str>,
        document_sha256: Option<&str>,
        severity: &str,
        details: Value,
    ) -> AuditEntry {
        let mut guard = self.last_hash.lock().unwrap();
        let prev_hash = guard.clone();

        let mut entry = AuditEntry {
            event_id: Uuid::new_v4().to_string(),
            timestamp_utc: Utc::now().to_rfc3339(),
            event_type: event_type.to_string(),
            severity: severity.to_uppercase(),
            actor: user_id.to_string(),
            user_id: user_id.to_string(),
            notebook_id: notebook_id.map(String::from),
            document_sha256: document_sha256.map(String::from),
            details,
            prev_hash,
            standard: "ISO/IEC-27037:2012+ISO/IEC-42001+NIST-AI-RMF".to_string(),
            hmac_sha256: String::new(),
        };

        let val = serde_json::to_value(&entry).unwrap_or(Value::Null);
        let sig = self.compute_hmac(&val);
        entry.hmac_sha256 = sig.clone();
        *guard = sig;

        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(&self.log_file) {
            let line = serde_json::to_string(&entry).unwrap_or_default();
            let _ = writeln!(file, "{}", line);
            let _ = file.flush();
        }

        entry
    }

    pub fn verify_log_integrity(&self) -> AuditChainIntegrity {
        if !self.log_file.exists() {
            return AuditChainIntegrity {
                valid: true,
                total_events: 0,
                corrupted_events: vec![],
                broken_links: vec![],
                last_chain_hash: GENESIS_HASH.to_string(),
                status: "EMPTY_CHAIN".to_string(),
            };
        }

        let Ok(file) = fs::File::open(&self.log_file) else {
            return AuditChainIntegrity {
                valid: false,
                total_events: 0,
                corrupted_events: vec![1],
                broken_links: vec![],
                last_chain_hash: GENESIS_HASH.to_string(),
                status: "READ_ERROR".to_string(),
            };
        };

        let mut corrupted = Vec::new();
        let mut broken_links = Vec::new();
        let mut expected_prev = GENESIS_HASH.to_string();
        let mut total = 0usize;

        for (idx, line_res) in BufReader::new(file).lines().enumerate() {
            let line_num = idx + 1;
            let Ok(raw) = line_res else {
                corrupted.push(line_num);
                continue;
            };
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                continue;
            }
            total += 1;

            let Ok(entry) = serde_json::from_str::<Value>(trimmed) else {
                corrupted.push(line_num);
                continue;
            };

            let recorded_sig = entry
                .get("hmac_sha256")
                .or_else(|| entry.get("signature_hash"))
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let recorded_prev = entry.get("prev_hash").and_then(|v| v.as_str()).unwrap_or("");

            if recorded_prev.as_bytes().ct_eq(expected_prev.as_bytes()).unwrap_u8() != 1 {
                broken_links.push(line_num);
            }

            let expected_sig = self.compute_hmac(&entry);
            if recorded_sig.as_bytes().ct_eq(expected_sig.as_bytes()).unwrap_u8() != 1 {
                corrupted.push(line_num);
            }

            expected_prev = recorded_sig.to_string();
        }

        let valid = corrupted.is_empty() && broken_links.is_empty();
        AuditChainIntegrity {
            valid,
            total_events: total,
            corrupted_events: corrupted,
            broken_links,
            last_chain_hash: expected_prev,
            status: if valid {
                "CHAIN_VERIFIED".to_string()
            } else {
                "TAMPERING_DETECTED".to_string()
            },
        }
    }

    pub fn get_recent_events(&self, limit: usize) -> Vec<Value> {
        let Ok(file) = fs::File::open(&self.log_file) else {
            return Vec::new();
        };
        let lines: Vec<String> = BufReader::new(file)
            .lines()
            .map_while(Result::ok)
            .filter(|l| !l.trim().is_empty())
            .collect();
        lines
            .into_iter()
            .rev()
            .take(limit)
            .filter_map(|l| serde_json::from_str::<Value>(&l).ok())
            .collect()
    }
}
