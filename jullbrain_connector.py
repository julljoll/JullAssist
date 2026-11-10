"""
jullbrain_connector.py — Conector e Ingestor Nativo del Núcleo JullBrain (RAG/)
Lee y sincroniza directamente la información preparada por https://github.com/julljoll/JullBrain.git:
  1. RAG/Informacion_docling_rag/ (Markdown legalizado con YAML Frontmatter + JSON Docling)
  2. RAG/normativas_chunks/       (hierarchical_chunks.json de IBM Docling + Vectores Granite R2 768d)
  3. RAG/modelos_ia/              (Bóveda criptográfica local SHA-256)
  4. RAG/notebooks_db/            (Expedientes jurídicos firmados con SHA-256)
  5. pipeline_config.json         (Parámetros deterministas de JullBrain v0.2.0)
"""

from __future__ import annotations

import hashlib
import json
import logging
import os
import re
from pathlib import Path
from typing import Any, Dict, List, Optional, Tuple

logger = logging.getLogger("JullAssist.JullBrainConnector")

BASE_DIR = Path(__file__).resolve().parent
ASSISTANT_CONFIG_PATH = BASE_DIR / "assistant_config.json"

YAML_FRONTMATTER_RE = re.compile(r"^---\s*\n(.*?)\n---\s*\n", re.DOTALL)
YAML_KV_RE = re.compile(r"^([a-zA-Z0-9_]+)\s*:\s*(.+)$")
ARTICLE_HEADER_RE = re.compile(
    r"(?:^|\n)(?:#{1,6}\s*)?(?:Art[ií]culo|ART[IÍ]CULO|Art\.)\s*(\d+[°º]?[\w\-]*)",
    re.IGNORECASE,
)
CHAPTER_RE = re.compile(r"(T[IÍ]TULO\s+[IVXLCDM\d]+[^\n]*|CAP[IÍ]TULO\s+[IVXLCDM\d]+[^\n]*)", re.IGNORECASE)


def parse_yaml_frontmatter(md_text: str) -> Tuple[Dict[str, Any], str]:
    """
    Extrae el bloque YAML frontmatter generado por metadata_extractor.py de JullBrain
    y devuelve (metadatos_dict, cuerpo_markdown).
    """
    match = YAML_FRONTMATTER_RE.match(md_text)
    if not match:
        return {}, md_text

    raw_yaml = match.group(1)
    body = md_text[match.end() :]
    meta: Dict[str, Any] = {}

    for line in raw_yaml.splitlines():
        line = line.strip()
        if not line or line.startswith("#"):
            continue
        kv = YAML_KV_RE.match(line)
        if not kv:
            continue
        key = kv.group(1).strip()
        val_str = kv.group(2).strip()

        if val_str.startswith("[") and val_str.endswith("]"):
            items = [x.strip().strip('"').strip("'") for x in val_str[1:-1].split(",") if x.strip()]
            meta[key] = items
        elif val_str.isdigit():
            meta[key] = int(val_str)
        else:
            meta[key] = val_str.strip('"').strip("'")

    return meta, body


class JullBrainConnector:
    """
    Conector soberano que enlaza JullAssist con el directorio RAG/ preparado por JullBrain
    (ya sea montado en Podman en /app/RAG o en ../JullBrain/RAG).
    """

    def __init__(self, custom_rag_dir: Optional[str | Path] = None) -> None:
        self.config = self._load_assistant_config()
        self.rag_dir = self._resolve_rag_dir(custom_rag_dir)
        self.jullbrain_root = self.rag_dir.parent
        self.jullbrain_pipeline_cfg = self._load_jullbrain_pipeline_config()

        self.datos_brutos_dir = self.rag_dir / "datos_brutos"
        self.docling_rag_dir = self.rag_dir / "Informacion_docling_rag"
        self.chunks_dir = self.rag_dir / "normativas_chunks"
        self.modelos_ia_dir = self.rag_dir / "modelos_ia"
        self.notebooks_db_dir = self.rag_dir / "notebooks_db"
        self.lightrag_db_dir = self.rag_dir / "lightrag_db"

    def _load_assistant_config(self) -> Dict[str, Any]:
        if ASSISTANT_CONFIG_PATH.exists():
            try:
                return json.loads(ASSISTANT_CONFIG_PATH.read_text(encoding="utf-8"))
            except Exception as e:
                logger.warning("Error leyendo assistant_config.json: %s", e)
        return {}

    def _resolve_rag_dir(self, custom_rag_dir: Optional[str | Path] = None) -> Path:
        """
        Busca el núcleo RAG/ en el siguiente orden de prioridad:
        1. Ruta explícita pasada por parámetro.
        2. Variable de entorno JULLBRAIN_RAG_PATH o JULLASSIST_RAG_DIR (si contiene datos).
        3. /app/RAG (montaje nativo dentro de contenedor Podman).
        4. ./RAG local (si ya tiene normativas_chunks o Informacion_docling_rag poblados).
        5. ../JullBrain/RAG (directorio hermano preparado por JullBrain).
        """
        candidates: List[Path] = []
        if custom_rag_dir:
            candidates.append(Path(custom_rag_dir))

        env_jb = os.environ.get("JULLBRAIN_RAG_PATH")
        if env_jb:
            candidates.append(Path(env_jb))

        env_ja = os.environ.get("JULLASSIST_RAG_DIR")
        if env_ja:
            candidates.append(Path(env_ja))

        candidates.extend([
            Path("/app/RAG"),
            BASE_DIR / "RAG",
            BASE_DIR.parent / "JullBrain" / "RAG",
        ])

        # Preferir el candidato que tenga documentos reales en Informacion_docling_rag o normativas_chunks
        for cand in candidates:
            try:
                resolved = cand.resolve()
                if resolved.exists():
                    info_dir = resolved / "Informacion_docling_rag"
                    chunks_dir = resolved / "normativas_chunks"
                    has_md = info_dir.exists() and any(info_dir.rglob("*.md"))
                    has_chunks = chunks_dir.exists() and any(chunks_dir.rglob("*.json"))
                    if has_md or has_chunks:
                        return resolved
            except Exception:
                continue

        # Fallback: crear ./RAG local si no existe ninguno poblado
        fallback = (BASE_DIR / "RAG").resolve()
        fallback.mkdir(parents=True, exist_ok=True)
        return fallback

    def _load_jullbrain_pipeline_config(self) -> Dict[str, Any]:
        """Lee pipeline_config.json desde JullBrain si está disponible."""
        candidates = [
            self.jullbrain_root / "pipeline_config.json",
            BASE_DIR.parent / "JullBrain" / "pipeline_config.json",
            BASE_DIR / "pipeline_config.json",
        ]
        for c in candidates:
            if c.exists():
                try:
                    return json.loads(c.read_text(encoding="utf-8"))
                except Exception:
                    continue
        return {}

    def get_effective_parameters(self) -> Dict[str, Any]:
        """
        Devuelve los parámetros efectivos combinando pipeline_config.json de JullBrain
        con la configuración Dual (IBM + Microsoft) de JullAssist.
        """
        jb = self.jullbrain_pipeline_cfg
        ibm_cfg = self.config.get("modelos_ibm", {})
        ms_cfg = self.config.get("modelos_microsoft", {})
        dual_cfg = self.config.get("orquestacion_dual", {})

        return {
            "jullbrain_version": jb.get("version", "0.2.0"),
            "jullassist_version": self.config.get("version", "1.0.0"),
            "rag_directory": str(self.rag_dir),
            "min_article_chars": jb.get("min_article_chars", self.config.get("min_article_chars", 50)),
            "quality_threshold_critical": jb.get("quality_threshold_critical", 0.90),
            "quality_threshold_warning": jb.get("quality_threshold_warning", 0.95),
            "ibm_models": {
                "llm": jb.get("granite_model", ibm_cfg.get("llm_model", "ibm-granite/granite-3.3-8b-instruct-GGUF")),
                "ollama_tag": ibm_cfg.get("ollama_llm_tag", "granite3.3:8b"),
                "embedding_model": jb.get(
                    "ragflow_embedding_model",
                    ibm_cfg.get("embedding_model", "ibm-granite/granite-embedding-311m-multilingual-r2"),
                ),
                "embedding_dim": ibm_cfg.get("embedding_dim", 768),
                "guardian_model": jb.get("guardian_model", ibm_cfg.get("guardian_model", "granite3.2-guardian:5b")),
                "guardian_threshold": jb.get("guardian_confidence_threshold", 0.85),
                "temperature": jb.get("granite_temperature", ibm_cfg.get("temperature", 0.0)),
                "top_p": jb.get("granite_top_p", ibm_cfg.get("top_p", 0.05)),
                "top_k": jb.get("granite_top_k", ibm_cfg.get("top_k", 20)),
                "repeat_penalty": jb.get("granite_repeat_penalty", ibm_cfg.get("repeat_penalty", 1.15)),
                "fixed_seed": jb.get("granite_fixed_seed", ibm_cfg.get("fixed_seed", 42)),
                "context_window": jb.get("granite_context_window", ibm_cfg.get("context_window", 128000)),
            },
            "microsoft_models": {
                "reasoning_llm": ms_cfg.get("reasoning_llm_model", "microsoft/phi-4"),
                "ollama_tag": ms_cfg.get("ollama_phi4_tag", "phi4:14b"),
                "ollama_mini_tag": ms_cfg.get("ollama_phi_mini_tag", "phi4-mini:3.8b"),
                "verifier_role": ms_cfg.get("verifier_role", "stanford_reglab_semantic_judge"),
                "reranker_model": ms_cfg.get("reranker_model", "cross-encoder/ms-marco-MiniLM-L-6-v2"),
                "temperature": ms_cfg.get("temperature", 0.0),
                "fixed_seed": ms_cfg.get("fixed_seed", 42),
            },
            "dual_orchestration": dual_cfg,
            "ciberseguridad_ibm": jb.get("ciberseguridad_ibm", self.config.get("ciberseguridad_ibm", {})),
        }

    def scan_corpus_inventory(self) -> Dict[str, Any]:
        """
        Escanea el inventario completo de documentos Markdown y archivos de chunks
        preparados por JullBrain en RAG/.
        """
        md_files = list(self.docling_rag_dir.rglob("*.md")) if self.docling_rag_dir.exists() else []
        chunk_files = list(self.chunks_dir.rglob("*.json")) if self.chunks_dir.exists() else []
        categories: Dict[str, int] = {}

        for md_path in md_files:
            try:
                rel = md_path.relative_to(self.docling_rag_dir)
                cat = rel.parts[0] if len(rel.parts) > 1 else "General"
            except Exception:
                cat = "General"
            categories[cat] = categories.get(cat, 0) + 1

        notebooks_count = 0
        if self.notebooks_db_dir.exists():
            notebooks_count = sum(
                1 for p in self.notebooks_db_dir.iterdir() if p.is_dir() and (p / "metadata.json").exists()
            )

        return {
            "rag_dir": str(self.rag_dir),
            "connected": self.docling_rag_dir.exists() or self.chunks_dir.exists(),
            "markdown_documents_count": len(md_files),
            "chunk_files_count": len(chunk_files),
            "categories": categories,
            "notebooks_count": notebooks_count,
            "model_vault_exists": self.modelos_ia_dir.exists(),
        }

    def _build_metadata_lookup(self) -> Dict[str, Dict[str, Any]]:
        """
        Construye un mapa {stem_normalizado: yaml_metadata} desde RAG/Informacion_docling_rag/
        para enriquecer los chunks de RAG/normativas_chunks/ con Gaceta Oficial, Fecha, Hash SHA-256, etc.
        """
        lookup: Dict[str, Dict[str, Any]] = {}
        if not self.docling_rag_dir.exists():
            return lookup

        for md_path in self.docling_rag_dir.rglob("*.md"):
            try:
                raw_head = md_path.read_text(encoding="utf-8", errors="replace")[:4096]
                meta, _ = parse_yaml_frontmatter(raw_head)
                rel = md_path.relative_to(self.docling_rag_dir)
                category = rel.parts[0] if len(rel.parts) > 1 else "General"
                meta["category_folder"] = category
                meta["md_filename"] = md_path.name
                lookup[md_path.stem.lower()] = meta
            except Exception:
                continue
        return lookup

    def load_normalized_chunks(self, max_files: Optional[int] = None) -> List[Dict[str, Any]]:
        """
        Lee todos los archivos hierarchical_chunks.json (y documentos Markdown sin chunk JSON)
        preparados por JullBrain, normalizando cada fragmento al esquema canónico de JullAssist:
          - chunk_id
          - document_id
          - nombre_oficial
          - tipo_instrumento
          - gaceta_oficial
          - fecha_publicacion
          - category
          - chapter
          - article
          - page_number
          - bbox
          - content
          - hash_pdf_sha256
          - embedding (si ya fue pre-calculado por granite_embedder.py)
        """
        min_chars = int(self.get_effective_parameters().get("min_article_chars", 50))
        meta_lookup = self._build_metadata_lookup()
        normalized_chunks: List[Dict[str, Any]] = []
        processed_stems = set()

        if self.chunks_dir.exists():
            chunk_files = sorted(self.chunks_dir.rglob("*.json"))
            if max_files is not None:
                chunk_files = chunk_files[:max_files]

            for cfile in chunk_files:
                try:
                    raw_json = json.loads(cfile.read_text(encoding="utf-8", errors="replace"))
                except Exception as e:
                    logger.warning("No se pudo leer %s: %s", cfile, e)
                    continue

                if isinstance(raw_json, dict) and "chunks" in raw_json:
                    items = raw_json["chunks"]
                elif isinstance(raw_json, list):
                    items = raw_json
                else:
                    continue

                rel = cfile.relative_to(self.chunks_dir)
                category = rel.parts[0] if len(rel.parts) > 1 else "General"
                doc_folder = cfile.parent.name if cfile.parent != self.chunks_dir else cfile.stem
                doc_key = doc_folder.lower()
                processed_stems.add(doc_key)

                doc_meta = meta_lookup.get(doc_key, {})
                nombre_oficial = doc_meta.get("nombre_oficial") or doc_folder
                tipo_instrumento = doc_meta.get("tipo_instrumento", "Instrumento Legal")
                gaceta_oficial = doc_meta.get("gaceta_oficial", "")
                fecha_publicacion = doc_meta.get("fecha_publicacion", "")
                hash_pdf = doc_meta.get("hash_pdf_sha256", "")

                for idx, item in enumerate(items):
                    if not isinstance(item, dict):
                        continue
                    text = str(item.get("content") or item.get("text") or item.get("texto") or "").strip()
                    if len(text) < min_chars:
                        continue

                    # Extraer metadatos internos de Docling (meta.doc_items[].prov[].page_no, headings)
                    docling_meta = item.get("meta") if isinstance(item.get("meta"), dict) else {}
                    headings = docling_meta.get("headings") or []
                    chapter_str = " / ".join(str(h) for h in headings) if headings else str(item.get("chapter", "N/A"))

                    page_no = item.get("page_number", 1)
                    bbox = None
                    doc_items = docling_meta.get("doc_items") or []
                    if doc_items and isinstance(doc_items[0], dict):
                        provs = doc_items[0].get("prov") or []
                        if provs and isinstance(provs[0], dict):
                            page_no = provs[0].get("page_no", page_no)
                            bbox = provs[0].get("bbox")

                    # Detectar número de artículo en el texto o encabezados
                    art_str = str(item.get("article") or item.get("article_number") or "")
                    if not art_str or art_str == "N/A":
                        art_match = ARTICLE_HEADER_RE.search(f"{chapter_str}\n{text[:300]}")
                        art_str = f"Artículo {art_match.group(1)}" if art_match else "Disposición Normativa"

                    short_hash = hashlib.sha256(f"{doc_folder}:{idx}:{text[:120]}".encode("utf-8")).hexdigest()[:10]
                    chunk_id = str(item.get("id") or item.get("chunk_id") or f"{doc_folder[:24]}-c{idx + 1}-{short_hash}")

                    chunk_record: Dict[str, Any] = {
                        "id": chunk_id,
                        "chunk_id": chunk_id,
                        "document_id": doc_folder,
                        "nombre_oficial": nombre_oficial,
                        "tipo_instrumento": tipo_instrumento,
                        "gaceta_oficial": gaceta_oficial,
                        "fecha_publicacion": fecha_publicacion,
                        "category": category,
                        "chapter": chapter_str or "Disposiciones Generales",
                        "article": art_str,
                        "clause": str(item.get("clause", "N/A")),
                        "page_number": int(page_no) if isinstance(page_no, (int, float)) else 1,
                        "bbox": bbox,
                        "content": text,
                        "hash_pdf_sha256": hash_pdf,
                        "doc_tags": doc_meta.get("categorias", [category.lower()]),
                    }
                    if isinstance(item.get("embedding"), list):
                        chunk_record["embedding"] = item["embedding"]

                    normalized_chunks.append(chunk_record)

        # Incluir también artículos de archivos Markdown en Informacion_docling_rag que aún no tengan JSON en normativas_chunks
        if self.docling_rag_dir.exists():
            md_files = sorted(self.docling_rag_dir.rglob("*.md"))
            if max_files is not None:
                md_files = md_files[:max_files]

            for md_path in md_files:
                stem_key = md_path.stem.lower()
                if stem_key in processed_stems:
                    continue
                try:
                    raw_md = md_path.read_text(encoding="utf-8", errors="replace")
                except Exception:
                    continue

                meta, body = parse_yaml_frontmatter(raw_md)
                rel = md_path.relative_to(self.docling_rag_dir)
                category = rel.parts[0] if len(rel.parts) > 1 else "General"
                md_chunks = self._split_markdown_by_articles(
                    body=body,
                    doc_id=md_path.stem,
                    category=category,
                    meta=meta,
                    min_chars=min_chars,
                )
                normalized_chunks.extend(md_chunks)

        logger.info(
            "JullBrainConnector: %d fragmentos jurídicos cargados desde %s",
            len(normalized_chunks),
            self.rag_dir,
        )
        return normalized_chunks

    def _split_markdown_by_articles(
        self,
        body: str,
        doc_id: str,
        category: str,
        meta: Dict[str, Any],
        min_chars: int = 50,
    ) -> List[Dict[str, Any]]:
        """Divide un documento Markdown legalizado de JullBrain por artículos atómicos."""
        chunks: List[Dict[str, Any]] = []
        # Separar por encabezados de artículo (###### Articulo N) o secciones H2/H3
        parts = re.split(r"(?=\n#{2,6}\s+)", body)
        current_chapter = "Disposiciones Generales"

        for idx, part in enumerate(parts):
            text = part.strip()
            if len(text) < min_chars:
                continue

            chap_match = CHAPTER_RE.search(text[:250])
            if chap_match:
                current_chapter = chap_match.group(1).strip()

            art_match = ARTICLE_HEADER_RE.search(text[:200])
            art_str = f"Artículo {art_match.group(1)}" if art_match else "Sección Normativa"

            short_hash = hashlib.sha256(f"{doc_id}:md:{idx}:{text[:100]}".encode("utf-8")).hexdigest()[:10]
            chunk_id = f"{doc_id[:24]}-md{idx + 1}-{short_hash}"

            chunks.append({
                "id": chunk_id,
                "chunk_id": chunk_id,
                "document_id": doc_id,
                "nombre_oficial": meta.get("nombre_oficial", doc_id),
                "tipo_instrumento": meta.get("tipo_instrumento", "Instrumento Legal"),
                "gaceta_oficial": meta.get("gaceta_oficial", ""),
                "fecha_publicacion": meta.get("fecha_publicacion", ""),
                "category": category,
                "chapter": current_chapter,
                "article": art_str,
                "clause": "N/A",
                "page_number": 1,
                "bbox": None,
                "content": text,
                "hash_pdf_sha256": meta.get("hash_pdf_sha256", ""),
                "doc_tags": meta.get("categorias", [category.lower()]),
            })
        return chunks


default_jullbrain_connector = JullBrainConnector()

