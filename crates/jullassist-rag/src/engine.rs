use jullassist_connector::JullBrainConnector;
use jullassist_core::{LegalChunk, ScoredChunk};
use regex::Regex;
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};
use std::sync::{OnceLock, RwLock};
use std::time::Duration;

fn non_word_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"[^\w\sñ]").unwrap())
}

fn thousand_dot_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b(\d{1,2})\.(\d{3})\b").unwrap())
}

fn req_art_block_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?i)\bart(?:[ií]culos?|s?\.)\s*(?:n[°º\.]\s*)?(\d{1,2}\.\d{3}|\d{1,4})(?:\s*[°º\.])?((?:\s*(?:,|y|e)\s*(?:\d{1,2}\.\d{3}|\d{1,4})(?:\s*[°º\.])?)*)",
        )
        .unwrap()
    })
}

fn art_digits_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(\d{1,2}\.\d{3}|\d{1,4})").unwrap())
}

const SPANISH_STOPWORDS: &[&str] = &[
    "el", "la", "los", "las", "un", "una", "unos", "unas", "de", "del", "al", "a", "en", "por",
    "para", "con", "sin", "sobre", "entre", "hacia", "hasta", "desde", "que", "cual", "cuales",
    "como", "cuando", "donde", "quien", "quienes", "es", "son", "sea", "ser", "era", "fue", "sido",
    "esta", "este", "esto", "estos", "estas", "ese", "esa", "esos", "esas", "aquel", "aquella",
    "su", "sus", "mi", "tu", "se", "lo", "le", "les", "me", "te", "nos", "y", "e", "o", "u", "ni",
    "pero", "sino", "si", "no", "mas", "muy", "todo", "toda", "todos", "todas", "otro", "otra",
    "otros", "otras", "mismo", "misma", "tal", "tales", "cada", "algun", "alguna", "algunos",
    "algunas", "ningun", "ninguna",
];

const QUERY_FRAMING_TERMS: &[&str] = &[
    "articulo", "articulos", "art", "arts", "ley", "leyes", "codigo", "codigos", "decreto",
    "reglamento", "norma", "normas", "normativa", "establece", "establecida", "establecido",
    "dispone", "dispuesto", "dice", "decia", "segun", "especifica", "senala", "indica", "regula",
    "consta", "respecto", "acerca",
];

fn normalize_accents_es(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            'á' | 'Á' | 'à' | 'À' | 'â' | 'Â' => 'a',
            'é' | 'É' | 'è' | 'È' | 'ê' | 'Ê' => 'e',
            'í' | 'Í' | 'ì' | 'Ì' | 'î' | 'Î' => 'i',
            'ó' | 'Ó' | 'ò' | 'Ò' | 'ô' | 'Ô' => 'o',
            'ú' | 'Ú' | 'ù' | 'Ù' | 'û' | 'Û' | 'ü' | 'Ü' => 'u',
            'Ñ' => 'ñ',
            other => other,
        })
        .collect()
}

/// Tokenizador jurídico español (adaptado de JullBrain): colapsa miles (`1.000` -> `1000`),
/// normaliza tildes preservando la `ñ` y conserva dígitos de artículos y gacetas.
pub fn tokenize_es(text: &str) -> Vec<String> {
    if text.is_empty() {
        return Vec::new();
    }
    let collapsed = thousand_dot_re().replace_all(text, "$1$2");
    let norm = normalize_accents_es(&collapsed.to_lowercase());
    let clean = non_word_re().replace_all(&norm, " ");
    clean
        .split_whitespace()
        .filter(|t| t.chars().count() > 1 || t.chars().all(|c| c.is_ascii_digit()))
        .map(String::from)
        .collect()
}

fn extract_query_article_nums(query: &str) -> Vec<String> {
    let mut nums = HashSet::new();
    for caps in req_art_block_re().captures_iter(query) {
        if let Some(first) = caps.get(1) {
            nums.insert(first.as_str().replace('.', ""));
        }
        if let Some(tail) = caps.get(2) {
            for m in art_digits_re().find_iter(tail.as_str()) {
                nums.insert(m.as_str().replace('.', ""));
            }
        }
    }
    nums.into_iter().collect()
}

struct CorpusIndex {
    chunks: Vec<LegalChunk>,
    doc_lens: Vec<usize>,
    tf_maps: Vec<HashMap<String, usize>>,
    df: HashMap<String, usize>,
    avgdl: f64,
    is_loaded: bool,
}

impl Default for CorpusIndex {
    fn default() -> Self {
        Self {
            chunks: Vec::new(),
            doc_lens: Vec::new(),
            tf_maps: Vec::new(),
            df: HashMap::new(),
            avgdl: 1.0,
            is_loaded: false,
        }
    }
}

pub struct HybridLegalRAGEngine {
    pub connector: JullBrainConnector,
    pub ollama_host: String,
    pub embedding_model: String,
    http_client: reqwest::Client,
    index: RwLock<CorpusIndex>,
}

impl HybridLegalRAGEngine {
    pub fn new(connector: JullBrainConnector) -> Self {
        let params = connector.get_effective_parameters();
        let ollama_host = std::env::var("OLLAMA_HOST")
            .unwrap_or_else(|_| "http://localhost:11434".to_string())
            .trim_end_matches('/')
            .to_string();
        let http_client = reqwest::Client::builder()
            .timeout(Duration::from_millis(1500))
            .build()
            .unwrap_or_default();

        Self {
            embedding_model: params.ibm_models.ollama_embedding_tag,
            connector,
            ollama_host,
            http_client,
            index: RwLock::new(CorpusIndex::default()),
        }
    }

    pub fn ensure_corpus_loaded(&self, force_reload: bool) -> usize {
        {
            let guard = self.index.read().unwrap();
            if guard.is_loaded && !force_reload {
                return guard.chunks.len();
            }
        }

        let chunks = self.connector.load_normalized_chunks(None);
        let mut doc_lens = Vec::with_capacity(chunks.len());
        let mut tf_maps = Vec::with_capacity(chunks.len());
        let mut df: HashMap<String, usize> = HashMap::new();
        let mut total_len = 0usize;

        for c in &chunks {
            let searchable = format!(
                "{} {} {} {} {} {} {} {}",
                c.content,
                c.article,
                c.chapter,
                c.nombre_oficial,
                c.document_id,
                c.category,
                c.rama_derecho,
                c.gaceta_oficial
            );
            let toks = tokenize_es(&searchable);
            total_len += toks.len();
            doc_lens.push(toks.len());
            let mut tf: HashMap<String, usize> = HashMap::new();
            for t in toks {
                *tf.entry(t).or_insert(0) += 1;
            }
            for unique_t in tf.keys() {
                *df.entry(unique_t.clone()).or_insert(0) += 1;
            }
            tf_maps.push(tf);
        }

        let n_docs = chunks.len();
        let avgdl = total_len as f64 / n_docs.max(1) as f64;

        let mut guard = self.index.write().unwrap();
        guard.chunks = chunks;
        guard.doc_lens = doc_lens;
        guard.tf_maps = tf_maps;
        guard.df = df;
        guard.avgdl = avgdl.max(1.0);
        guard.is_loaded = true;

        tracing::info!("Corpus JullBrain indexado en motor híbrido Rust: {} fragmentos.", n_docs);
        n_docs
    }

    pub async fn try_embed_query(&self, query: &str) -> Vec<f32> {
        let url = format!("{}/api/embeddings", self.ollama_host);
        let payload = json!({ "model": self.embedding_model, "prompt": query });
        let Ok(resp) = self.http_client.post(&url).json(&payload).send().await else {
            return Vec::new();
        };
        let Ok(body) = resp.json::<Value>().await else {
            return Vec::new();
        };
        body.get("embedding")
            .and_then(|v| v.as_array())
            .map(|arr| {
                arr.iter()
                    .filter_map(|x| x.as_f64().map(|f| f as f32))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn bm25_search(
        &self,
        query: &str,
        category_filter: Option<&str>,
        top_k: usize,
    ) -> Vec<(usize, f64)> {
        self.ensure_corpus_loaded(false);
        let guard = self.index.read().unwrap();
        if guard.chunks.is_empty() {
            return Vec::new();
        }
        let raw_tokens = tokenize_es(query);
        if raw_tokens.is_empty() {
            return Vec::new();
        }
        let filtered_tokens: Vec<String> = raw_tokens
            .iter()
            .filter(|t| {
                !SPANISH_STOPWORDS.contains(&t.as_str()) && !QUERY_FRAMING_TERMS.contains(&t.as_str())
            })
            .cloned()
            .collect();
        let query_tokens = if filtered_tokens.is_empty() {
            raw_tokens
        } else {
            filtered_tokens
        };

        let n_docs = guard.chunks.len() as f64;
        let k1 = 1.5_f64;
        let b = 0.75_f64;
        let cat_norm = category_filter
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty() && s != "todas");

        let requested_arts = extract_query_article_nums(query);

        let mut scored: Vec<(usize, f64)> = Vec::new();
        for (idx, chunk) in guard.chunks.iter().enumerate() {
            if let Some(ref cat) = cat_norm
                && chunk.category.to_lowercase() != *cat
                && chunk.rama_derecho.to_lowercase() != *cat
            {
                continue;
            }
            let doc_len = guard.doc_lens[idx] as f64;
            if doc_len == 0.0 {
                continue;
            }
            let tf_map = &guard.tf_maps[idx];
            let mut score = 0.0_f64;
            for qt in &query_tokens {
                let Some(&tf_u) = tf_map.get(qt) else {
                    continue;
                };
                let tf = tf_u as f64;
                let n_q = *guard.df.get(qt).unwrap_or(&0) as f64;
                let idf = ((n_docs - n_q + 0.5) / (n_q + 0.5) + 1.0).ln();
                let denom = tf + k1 * (1.0 - b + b * (doc_len / guard.avgdl));
                score += idf * (tf * (k1 + 1.0)) / denom.max(1e-6);
            }
            if score <= 0.0 {
                continue;
            }

            let art_low = chunk.article.to_lowercase();
            if !requested_arts.is_empty() {
                let art_hit = requested_arts.iter().any(|req_num| {
                    chunk.article_number.is_some_and(|n| n.to_string() == *req_num)
                        || art_low
                            .split_whitespace()
                            .any(|w| w.trim_matches(|c: char| !c.is_ascii_digit()) == req_num)
                });
                if art_hit {
                    score += 4.5;
                }
            } else if query_tokens.iter().any(|qt| art_low.contains(qt)) {
                score += 1.5;
            }

            let doc_title = normalize_accents_es(&format!("{} {}", chunk.nombre_oficial, chunk.document_id).to_lowercase());
            let title_hits = query_tokens
                .iter()
                .filter(|qt| qt.chars().count() > 3 && doc_title.contains(qt.as_str()))
                .count();
            score += title_hits as f64 * 0.8;

            scored.push((idx, (score * 10000.0).round() / 10000.0));
        }

        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        scored.truncate(top_k);
        scored
    }

    pub fn vector_search(
        &self,
        query_vector: &[f32],
        category_filter: Option<&str>,
        top_k: usize,
    ) -> Vec<(usize, f64)> {
        if query_vector.is_empty() {
            return Vec::new();
        }
        self.ensure_corpus_loaded(false);
        let guard = self.index.read().unwrap();
        let q_norm: f32 = query_vector.iter().map(|x| x * x).sum::<f32>().sqrt();
        if q_norm == 0.0 {
            return Vec::new();
        }
        let cat_norm = category_filter
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty() && s != "todas");

        let mut sims: Vec<(usize, f64)> = Vec::new();
        for (idx, chunk) in guard.chunks.iter().enumerate() {
            if let Some(ref cat) = cat_norm
                && chunk.category.to_lowercase() != *cat
                && chunk.rama_derecho.to_lowercase() != *cat
            {
                continue;
            }
            let Some(ref emb) = chunk.embedding else {
                continue;
            };
            if emb.len() != query_vector.len() {
                continue;
            }
            let dot: f32 = emb.iter().zip(query_vector.iter()).map(|(a, b)| a * b).sum();
            let e_norm: f32 = emb.iter().map(|x| x * x).sum::<f32>().sqrt();
            if e_norm == 0.0 {
                continue;
            }
            let sim = (dot / (q_norm * e_norm)) as f64;
            if sim > 0.05 {
                sims.push((idx, (sim * 10000.0).round() / 10000.0));
            }
        }
        sims.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        sims.truncate(top_k);
        sims
    }

    pub async fn hybrid_search(
        &self,
        query: &str,
        category_filter: Option<&str>,
        top_k: usize,
        rrf_k: usize,
    ) -> Vec<ScoredChunk> {
        let bm25_hits = self.bm25_search(query, category_filter, top_k);
        let q_vec = self.try_embed_query(query).await;
        let vec_hits = if !q_vec.is_empty() {
            self.vector_search(&q_vec, category_filter, top_k)
        } else {
            Vec::new()
        };

        let mut rrf_scores: HashMap<usize, f64> = HashMap::new();
        let mut bm25_map: HashMap<usize, f64> = HashMap::new();
        let mut vec_map: HashMap<usize, f64> = HashMap::new();

        for (rank, (idx, score)) in bm25_hits.iter().enumerate() {
            bm25_map.insert(*idx, *score);
            *rrf_scores.entry(*idx).or_insert(0.0) += 1.0 / (rrf_k + rank + 1) as f64;
        }
        for (rank, (idx, score)) in vec_hits.iter().enumerate() {
            vec_map.insert(*idx, *score);
            *rrf_scores.entry(*idx).or_insert(0.0) += 1.0 / (rrf_k + rank + 1) as f64;
        }

        let query_terms: HashSet<String> = tokenize_es(query).into_iter().collect();
        let guard = self.index.read().unwrap();
        let mut merged: Vec<ScoredChunk> = Vec::with_capacity(rrf_scores.len());

        for (idx, rrf_val) in rrf_scores {
            let chunk = guard.chunks[idx].clone();
            let content_low = chunk.content.to_lowercase();
            let art_low = chunk.article.to_lowercase();
            let overlap = query_terms
                .iter()
                .filter(|t| t.chars().count() > 2 && content_low.contains(t.as_str()))
                .count();
            let art_bonus = if query_terms
                .iter()
                .any(|t| t.chars().all(|c| c.is_ascii_digit()) && art_low.contains(t.as_str()))
            {
                0.25
            } else {
                0.0
            };
            let bm25_sc = *bm25_map.get(&idx).unwrap_or(&0.0);
            let vec_sc = *vec_map.get(&idx).unwrap_or(&0.0);
            let bm25_norm = (bm25_sc * 0.025).min(0.35);

            // Bonificación de vigencia para normas vigentes frente a históricas salvo que se pida histórico
            let vig_bonus = if chunk.estado_vigencia.eq_ignore_ascii_case("VIGENTE") {
                0.02
            } else {
                0.0
            };

            let rerank_score = (0.60 + (rrf_val * 6.0) + (overlap as f64 * 0.03) + art_bonus + bm25_norm + vig_bonus)
                .min(0.99);

            merged.push(ScoredChunk {
                chunk,
                bm25_score: bm25_sc,
                vector_score: vec_sc,
                rrf_score: (rrf_val * 100000.0).round() / 100000.0,
                reranker_score: (rerank_score * 10000.0).round() / 10000.0,
            });
        }

        merged.sort_by(|a, b| {
            b.reranker_score
                .partial_cmp(&a.reranker_score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| b.bm25_score.partial_cmp(&a.bm25_score).unwrap_or(std::cmp::Ordering::Equal))
        });
        merged.truncate(top_k);
        merged
    }
}
