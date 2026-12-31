#![forbid(unsafe_code)]

use jullassist_core::{CorpusInventory, EffectiveParameters, JullAssistConfig, LegalChunk};
use rayon::prelude::*;
use regex::Regex;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use walkdir::WalkDir;

#[derive(Debug, Clone, Default)]
pub struct DocYamlMeta {
    pub nombre_oficial: String,
    pub tipo_instrumento: String,
    pub rama_derecho: String,
    pub estado_vigencia: String,
    pub anio_norma: String,
    pub gaceta_oficial: String,
    pub fecha_publicacion: String,
    pub hash_pdf_sha256: String,
    pub categorias: Vec<String>,
}

fn frontmatter_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?s)^---\s*\r?\n(.*?)\r?\n---\s*\r?\n").unwrap())
}

fn article_header_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?im)(?:^|\n)(?:#{1,6}\s*)?(?:Art[ií]culo|ART[IÍ]CULO|Art\.)\s*(\d{1,2}\.\d{3}|\d{1,4})").unwrap()
    })
}

fn chapter_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(r"(?i)(T[IÍ]TULO\s+[IVXLCDM\d]+[^\n]*|CAP[IÍ]TULO\s+[IVXLCDM\d]+[^\n]*)").unwrap()
    })
}

fn md_split_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?m)^#{2,6}\s+").unwrap())
}

pub fn parse_yaml_frontmatter(md_text: &str) -> (DocYamlMeta, &str) {
    let mut meta = DocYamlMeta::default();
    let Some(caps) = frontmatter_re().captures(md_text) else {
        return (meta, md_text);
    };
    let raw_yaml = caps.get(1).map(|m| m.as_str()).unwrap_or("");
    let body = &md_text[caps.get(0).unwrap().end()..];

    for line in raw_yaml.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((k, v)) = trimmed.split_once(':') else {
            continue;
        };
        let key = k.trim();
        let val_raw = v.trim();
        let val = val_raw.trim_matches('"').trim_matches('\'').to_string();
        match key {
            "nombre_oficial" => meta.nombre_oficial = val,
            "tipo_instrumento" => meta.tipo_instrumento = val,
            "rama_derecho" => meta.rama_derecho = val,
            "estado_vigencia" => meta.estado_vigencia = val,
            "anio_norma" => meta.anio_norma = val,
            "gaceta_oficial" => meta.gaceta_oficial = val,
            "fecha_publicacion" => meta.fecha_publicacion = val,
            "hash_pdf_sha256" => meta.hash_pdf_sha256 = val,
            "categorias" => {
                if val_raw.starts_with('[') && val_raw.ends_with(']') {
                    meta.categorias = val_raw[1..val_raw.len() - 1]
                        .split(',')
                        .map(|s| s.trim().trim_matches('"').trim_matches('\'').to_string())
                        .filter(|s| !s.is_empty())
                        .collect();
                }
            }
            _ => {}
        }
    }
    (meta, body)
}

fn sha256_hex(input: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

/// Conector soberano que enlaza JullAssist (Rust) con el núcleo RAG/ preparado por JullBrain.
#[derive(Debug, Clone)]
pub struct JullBrainConnector {
    pub rag_dir: PathBuf,
    pub docling_rag_dir: PathBuf,
    pub chunks_dir: PathBuf,
    pub modelos_ia_dir: PathBuf,
    pub notebooks_db_dir: PathBuf,
    pub config: JullAssistConfig,
    pub jullbrain_pipeline_cfg: Value,
}

impl JullBrainConnector {
    pub fn new(custom_rag_dir: Option<PathBuf>) -> Self {
        let base_dir = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        let config = JullAssistConfig::load_from_path(&base_dir.join("assistant_config.json"));
        let rag_dir = Self::resolve_rag_dir(&base_dir, custom_rag_dir);
        let jullbrain_root = rag_dir.parent().unwrap_or(&base_dir).to_path_buf();
        let jullbrain_pipeline_cfg = Self::load_jullbrain_pipeline_config(&base_dir, &jullbrain_root);

        Self {
            docling_rag_dir: rag_dir.join("Informacion_docling_rag"),
            chunks_dir: rag_dir.join("normativas_chunks"),
            modelos_ia_dir: rag_dir.join("modelos_ia"),
            notebooks_db_dir: rag_dir.join("notebooks_db"),
            rag_dir,
            config,
            jullbrain_pipeline_cfg,
        }
    }

    fn resolve_rag_dir(base_dir: &Path, custom_rag_dir: Option<PathBuf>) -> PathBuf {
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Some(c) = custom_rag_dir {
            candidates.push(c);
        }
        if let Ok(env_jb) = std::env::var("JULLBRAIN_RAG_PATH") {
            candidates.push(PathBuf::from(env_jb));
        }
        if let Ok(env_ja) = std::env::var("JULLASSIST_RAG_DIR") {
            candidates.push(PathBuf::from(env_ja));
        }
        candidates.push(PathBuf::from("/app/RAG"));
        candidates.push(base_dir.join("RAG"));
        if let Some(parent) = base_dir.parent() {
            candidates.push(parent.join("JullBrain").join("RAG"));
        }

        for cand in candidates {
            if !cand.exists() {
                continue;
            }
            let info = cand.join("Informacion_docling_rag");
            let chunks = cand.join("normativas_chunks");
            let has_md = info.exists()
                && WalkDir::new(&info)
                    .max_depth(3)
                    .into_iter()
                    .flatten()
                    .any(|e| e.path().extension().is_some_and(|x| x == "md"));
            let has_chunks = chunks.exists()
                && WalkDir::new(&chunks)
                    .max_depth(4)
                    .into_iter()
                    .flatten()
                    .any(|e| e.path().extension().is_some_and(|x| x == "json"));
            if has_md || has_chunks {
                return cand.canonicalize().unwrap_or(cand);
            }
        }

        let fallback = base_dir.join("RAG");
        let _ = std::fs::create_dir_all(&fallback);
        fallback
    }

    fn load_jullbrain_pipeline_config(base_dir: &Path, jullbrain_root: &Path) -> Value {
        let mut candidates = vec![
            jullbrain_root.join("pipeline_config.json"),
            base_dir.join("pipeline_config.json"),
        ];
        if let Some(p) = base_dir.parent() {
            candidates.push(p.join("JullBrain").join("pipeline_config.json"));
        }
        for c in candidates {
            if let Ok(raw) = std::fs::read_to_string(&c)
                && let Ok(val) = serde_json::from_str::<Value>(&raw)
            {
                return val;
            }
        }
        Value::Null
    }

    pub fn get_effective_parameters(&self) -> EffectiveParameters {
        let mut ibm = self.config.modelos_ibm.clone();
        if let Some(t) = self.jullbrain_pipeline_cfg.get("granite_temperature").and_then(|v| v.as_f64()) {
            ibm.temperature = t.clamp(0.0, 0.1);
        }
        if let Some(s) = self.jullbrain_pipeline_cfg.get("granite_fixed_seed").and_then(|v| v.as_u64()) {
            ibm.fixed_seed = s;
        }
        if let Some(d) = self.jullbrain_pipeline_cfg.get("embedding_dim").and_then(|v| v.as_u64()) {
            ibm.embedding_dim = d as usize;
        }
        let jb_ver = self
            .jullbrain_pipeline_cfg
            .get("version")
            .and_then(|v| v.as_str())
            .unwrap_or("1.0.0")
            .to_string();
        let min_chars = self
            .jullbrain_pipeline_cfg
            .get("min_article_chars")
            .and_then(|v| v.as_u64())
            .map(|v| v as usize)
            .unwrap_or(self.config.min_article_chars);

        EffectiveParameters {
            jullbrain_version: jb_ver,
            jullassist_version: self.config.version.clone(),
            rag_directory: self.rag_dir.display().to_string(),
            min_article_chars: min_chars,
            ibm_models: ibm,
        }
    }

    pub fn scan_corpus_inventory(&self) -> CorpusInventory {
        let mut md_count = 0usize;
        let mut categories: HashMap<String, usize> = HashMap::new();

        if self.docling_rag_dir.exists() {
            for entry in WalkDir::new(&self.docling_rag_dir).into_iter().flatten() {
                let p = entry.path();
                if p.is_file() && p.extension().is_some_and(|e| e == "md") {
                    md_count += 1;
                    let cat = p
                        .strip_prefix(&self.docling_rag_dir)
                        .ok()
                        .and_then(|rel| rel.components().next())
                        .and_then(|c| c.as_os_str().to_str())
                        .filter(|_| {
                            p.strip_prefix(&self.docling_rag_dir)
                                .map(|r| r.components().count() > 1)
                                .unwrap_or(false)
                        })
                        .unwrap_or("General")
                        .to_string();
                    *categories.entry(cat).or_insert(0) += 1;
                }
            }
        }

        let chunk_files_count = if self.chunks_dir.exists() {
            WalkDir::new(&self.chunks_dir)
                .into_iter()
                .flatten()
                .filter(|e| e.path().is_file() && e.path().extension().is_some_and(|x| x == "json"))
                .count()
        } else {
            0
        };

        let notebooks_count = if self.notebooks_db_dir.exists() {
            std::fs::read_dir(&self.notebooks_db_dir)
                .ok()
                .into_iter()
                .flatten()
                .flatten()
                .filter(|e| e.path().is_dir() && e.path().join("metadata.json").exists())
                .count()
        } else {
            0
        };

        CorpusInventory {
            rag_dir: self.rag_dir.display().to_string(),
            connected: self.docling_rag_dir.exists() || self.chunks_dir.exists(),
            markdown_documents_count: md_count,
            chunk_files_count,
            categories,
            notebooks_count,
            model_vault_exists: self.modelos_ia_dir.exists(),
        }
    }

    fn build_metadata_lookup(&self) -> HashMap<String, (DocYamlMeta, String)> {
        let mut lookup = HashMap::new();
        if !self.docling_rag_dir.exists() {
            return lookup;
        }
        let md_files: Vec<PathBuf> = WalkDir::new(&self.docling_rag_dir)
            .into_iter()
            .flatten()
            .map(|e| e.path().to_path_buf())
            .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == "md"))
            .collect();

        let parsed: Vec<(String, DocYamlMeta, String)> = md_files
            .par_iter()
            .filter_map(|p| {
                let raw = std::fs::read_to_string(p).ok()?;
                let head: String = raw.chars().take(4096).collect();
                let (meta, _) = parse_yaml_frontmatter(&head);
                let stem = p.file_stem()?.to_string_lossy().to_lowercase();
                let cat = p
                    .strip_prefix(&self.docling_rag_dir)
                    .ok()
                    .and_then(|rel| {
                        if rel.components().count() > 1 {
                            rel.components().next().and_then(|c| c.as_os_str().to_str())
                        } else {
                            None
                        }
                    })
                    .unwrap_or("General")
                    .to_string();
                Some((stem, meta, cat))
            })
            .collect();

        for (stem, meta, cat) in parsed {
            lookup.insert(stem, (meta, cat));
        }
        lookup
    }

    pub fn load_normalized_chunks(&self, max_files: Option<usize>) -> Vec<LegalChunk> {
        let min_chars = self.get_effective_parameters().min_article_chars;
        let meta_lookup = self.build_metadata_lookup();
        let mut normalized: Vec<LegalChunk> = Vec::new();
        let mut processed_stems: HashSet<String> = HashSet::new();

        if self.chunks_dir.exists() {
            let mut chunk_files: Vec<PathBuf> = WalkDir::new(&self.chunks_dir)
                .into_iter()
                .flatten()
                .map(|e| e.path().to_path_buf())
                .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == "json"))
                .collect();
            chunk_files.sort();
            if let Some(max) = max_files {
                chunk_files.truncate(max);
            }

            for cf in &chunk_files {
                let doc_folder = cf
                    .parent()
                    .filter(|p| *p != self.chunks_dir)
                    .and_then(|p| p.file_name())
                    .or_else(|| cf.file_stem())
                    .map(|s| s.to_string_lossy().to_string())
                    .unwrap_or_else(|| "desconocido".to_string());
                processed_stems.insert(doc_folder.to_lowercase());
            }

            let chunks_from_json: Vec<LegalChunk> = chunk_files
                .par_iter()
                .flat_map(|cfile| self.parse_chunk_file(cfile, &meta_lookup, min_chars))
                .collect();
            normalized.extend(chunks_from_json);
        }

        if self.docling_rag_dir.exists() {
            let mut md_files: Vec<PathBuf> = WalkDir::new(&self.docling_rag_dir)
                .into_iter()
                .flatten()
                .map(|e| e.path().to_path_buf())
                .filter(|p| p.is_file() && p.extension().is_some_and(|e| e == "md"))
                .collect();
            md_files.sort();
            if let Some(max) = max_files {
                md_files.truncate(max);
            }

            let md_chunks: Vec<LegalChunk> = md_files
                .par_iter()
                .filter(|p| {
                    p.file_stem()
                        .map(|s| !processed_stems.contains(&s.to_string_lossy().to_lowercase()))
                        .unwrap_or(false)
                })
                .flat_map(|md_path| self.parse_markdown_fallback(md_path, min_chars))
                .collect();
            normalized.extend(md_chunks);
        }

        tracing::info!(
            "JullBrainConnector (Rust): {} fragmentos jurídicos cargados desde {}",
            normalized.len(),
            self.rag_dir.display()
        );
        normalized
    }

    fn parse_chunk_file(
        &self,
        cfile: &Path,
        meta_lookup: &HashMap<String, (DocYamlMeta, String)>,
        min_chars: usize,
    ) -> Vec<LegalChunk> {
        let Ok(raw_str) = std::fs::read_to_string(cfile) else {
            return Vec::new();
        };
        let Ok(raw_json) = serde_json::from_str::<Value>(&raw_str) else {
            return Vec::new();
        };
        let items = if let Some(arr) = raw_json.get("chunks").and_then(|v| v.as_array()) {
            arr
        } else if let Some(arr) = raw_json.as_array() {
            arr
        } else {
            return Vec::new();
        };

        let category = cfile
            .strip_prefix(&self.chunks_dir)
            .ok()
            .and_then(|rel| {
                if rel.components().count() > 1 {
                    rel.components().next().and_then(|c| c.as_os_str().to_str())
                } else {
                    None
                }
            })
            .unwrap_or("General")
            .to_string();

        let doc_folder = cfile
            .parent()
            .filter(|p| *p != self.chunks_dir)
            .and_then(|p| p.file_name())
            .or_else(|| cfile.file_stem())
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "documento".to_string());

        let doc_meta = meta_lookup.get(&doc_folder.to_lowercase()).map(|x| &x.0);
        let nombre_oficial = doc_meta
            .map(|m| m.nombre_oficial.as_str())
            .filter(|s| !s.is_empty() && *s != "INDICE DE ARTICULOS")
            .unwrap_or(&doc_folder)
            .to_string();

        let mut out = Vec::new();
        for (idx, item) in items.iter().enumerate() {
            let text = item
                .get("content")
                .or_else(|| item.get("text"))
                .or_else(|| item.get("texto"))
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim()
                .to_string();
            if text.chars().count() < min_chars {
                continue;
            }

            let docling_meta = item.get("meta");
            let chapter = docling_meta
                .and_then(|m| m.get("headings"))
                .and_then(|h| h.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_str())
                        .collect::<Vec<_>>()
                        .join(" / ")
                })
                .filter(|s| !s.is_empty())
                .or_else(|| item.get("chapter").and_then(|v| v.as_str()).map(String::from))
                .unwrap_or_else(|| "Disposiciones Generales".to_string());

            let prov = docling_meta
                .and_then(|m| m.get("doc_items"))
                .and_then(|d| d.as_array())
                .and_then(|d| d.first())
                .and_then(|d| d.get("prov"))
                .and_then(|p| p.as_array())
                .and_then(|p| p.first());

            let page_number = prov
                .and_then(|p| p.get("page_no"))
                .and_then(|v| v.as_u64())
                .or_else(|| item.get("page_number").and_then(|v| v.as_u64()))
                .unwrap_or(1) as u32;
            let bbox = prov.and_then(|p| p.get("bbox")).cloned();

            let mut art_str = item
                .get("article")
                .or_else(|| item.get("article_number"))
                .and_then(|v| {
                    v.as_str()
                        .map(String::from)
                        .or_else(|| v.as_u64().map(|n| format!("Artículo {}", n)))
                })
                .unwrap_or_default();

            let mut article_number: Option<u32> = item
                .get("article_number")
                .and_then(|v| v.as_u64())
                .map(|n| n as u32);

            if art_str.is_empty() || art_str == "N/A" {
                let probe = format!("{}\n{}", chapter, text.chars().take(300).collect::<String>());
                if let Some(cap) = article_header_re().captures(&probe) {
                    let num_clean = cap[1].replace('.', "");
                    article_number = num_clean.parse::<u32>().ok();
                    art_str = format!("Artículo {}", &cap[1]);
                } else {
                    art_str = "Disposición Normativa".to_string();
                }
            } else if article_number.is_none()
                && let Some(cap) = article_header_re().captures(&art_str)
            {
                article_number = cap[1].replace('.', "").parse::<u32>().ok();
            }

            let prefix: String = doc_folder.chars().take(24).collect();
            let short_hash: String = sha256_hex(&format!("{}:{}:{}", doc_folder, idx, text.chars().take(120).collect::<String>()))
                .chars()
                .take(10)
                .collect();
            let chunk_id = item
                .get("id")
                .or_else(|| item.get("chunk_id"))
                .and_then(|v| v.as_str())
                .map(String::from)
                .unwrap_or_else(|| format!("{}-c{}-{}", prefix, idx + 1, short_hash));

            let chunk_sha256 = item
                .get("chunk_sha256")
                .and_then(|v| v.as_str())
                .filter(|s| s.len() == 64)
                .map(String::from)
                .unwrap_or_else(|| sha256_hex(&text));

            let embedding = item
                .get("embedding")
                .and_then(|v| v.as_array())
                .map(|arr| {
                    arr.iter()
                        .filter_map(|x| x.as_f64().map(|f| f as f32))
                        .collect::<Vec<f32>>()
                })
                .filter(|v| !v.is_empty());

            out.push(LegalChunk {
                id: chunk_id.clone(),
                chunk_id,
                document_id: doc_folder.clone(),
                nombre_oficial: nombre_oficial.clone(),
                tipo_instrumento: doc_meta
                    .map(|m| m.tipo_instrumento.clone())
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "Instrumento Legal".to_string()),
                rama_derecho: item
                    .get("rama_derecho")
                    .and_then(|v| v.as_str())
                    .map(String::from)
                    .or_else(|| doc_meta.map(|m| m.rama_derecho.clone()).filter(|s| !s.is_empty()))
                    .unwrap_or_else(|| category.to_lowercase()),
                estado_vigencia: item
                    .get("estado_vigencia")
                    .and_then(|v| v.as_str())
                    .map(String::from)
                    .or_else(|| doc_meta.map(|m| m.estado_vigencia.clone()).filter(|s| !s.is_empty()))
                    .unwrap_or_else(|| "VIGENTE".to_string()),
                anio_norma: item
                    .get("anio_norma")
                    .and_then(|v| v.as_str())
                    .map(String::from)
                    .or_else(|| doc_meta.map(|m| m.anio_norma.clone()))
                    .unwrap_or_default(),
                gaceta_oficial: doc_meta.map(|m| m.gaceta_oficial.clone()).unwrap_or_default(),
                fecha_publicacion: doc_meta.map(|m| m.fecha_publicacion.clone()).unwrap_or_default(),
                category: category.clone(),
                chapter,
                article: art_str,
                article_number,
                clause: item
                    .get("clause")
                    .and_then(|v| v.as_str())
                    .unwrap_or("N/A")
                    .to_string(),
                page_number,
                bbox,
                content: text,
                hash_pdf_sha256: doc_meta.map(|m| m.hash_pdf_sha256.clone()).unwrap_or_default(),
                chunk_sha256,
                doc_tags: doc_meta
                    .map(|m| m.categorias.clone())
                    .filter(|v| !v.is_empty())
                    .unwrap_or_else(|| vec![category.to_lowercase()]),
                embedding,
            });
        }
        out
    }

    fn parse_markdown_fallback(&self, md_path: &Path, min_chars: usize) -> Vec<LegalChunk> {
        let Ok(raw_md) = std::fs::read_to_string(md_path) else {
            return Vec::new();
        };
        let (meta, body) = parse_yaml_frontmatter(&raw_md);
        let doc_id = md_path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "documento".to_string());
        let category = md_path
            .strip_prefix(&self.docling_rag_dir)
            .ok()
            .and_then(|rel| {
                if rel.components().count() > 1 {
                    rel.components().next().and_then(|c| c.as_os_str().to_str())
                } else {
                    None
                }
            })
            .unwrap_or("General")
            .to_string();

        let mut chunks = Vec::new();
        let mut current_chapter = "Disposiciones Generales".to_string();
        let mut offsets: Vec<usize> = md_split_re().find_iter(body).map(|m| m.start()).collect();
        if offsets.is_empty() || offsets[0] != 0 {
            offsets.insert(0, 0);
        }
        offsets.push(body.len());

        for (idx, win) in offsets.windows(2).enumerate() {
            let text = body[win[0]..win[1]].trim();
            if text.chars().count() < min_chars {
                continue;
            }
            let head: String = text.chars().take(250).collect();
            if let Some(ch) = chapter_re().captures(&head) {
                current_chapter = ch[1].trim().to_string();
            }
            let (art_str, art_num) = if let Some(cap) = article_header_re().captures(&head) {
                let n = cap[1].replace('.', "").parse::<u32>().ok();
                (format!("Artículo {}", &cap[1]), n)
            } else {
                ("Sección Normativa".to_string(), None)
            };

            let prefix: String = doc_id.chars().take(24).collect();
            let short_hash: String = sha256_hex(&format!("{}:md:{}:{}", doc_id, idx, text.chars().take(100).collect::<String>()))
                .chars()
                .take(10)
                .collect();
            let chunk_id = format!("{}-md{}-{}", prefix, idx + 1, short_hash);

            chunks.push(LegalChunk {
                id: chunk_id.clone(),
                chunk_id,
                document_id: doc_id.clone(),
                nombre_oficial: if meta.nombre_oficial.is_empty() || meta.nombre_oficial == "INDICE DE ARTICULOS" {
                    doc_id.clone()
                } else {
                    meta.nombre_oficial.clone()
                },
                tipo_instrumento: if meta.tipo_instrumento.is_empty() {
                    "Instrumento Legal".to_string()
                } else {
                    meta.tipo_instrumento.clone()
                },
                rama_derecho: if meta.rama_derecho.is_empty() {
                    category.to_lowercase()
                } else {
                    meta.rama_derecho.clone()
                },
                estado_vigencia: if meta.estado_vigencia.is_empty() {
                    "VIGENTE".to_string()
                } else {
                    meta.estado_vigencia.clone()
                },
                anio_norma: meta.anio_norma.clone(),
                gaceta_oficial: meta.gaceta_oficial.clone(),
                fecha_publicacion: meta.fecha_publicacion.clone(),
                category: category.clone(),
                chapter: current_chapter.clone(),
                article: art_str,
                article_number: art_num,
                clause: "N/A".to_string(),
                page_number: 1,
                bbox: None,
                content: text.to_string(),
                hash_pdf_sha256: meta.hash_pdf_sha256.clone(),
                chunk_sha256: sha256_hex(text),
                doc_tags: if meta.categorias.is_empty() {
                    vec![category.to_lowercase()]
                } else {
                    meta.categorias.clone()
                },
                embedding: None,
            });
        }
        chunks
    }
}
