"""
hybrid_rag_engine.py — Motor de Búsqueda Híbrida Legal-RAG (BM25 + Vectores 768d IBM Granite R2 + RRF + Reranker)
y Gestor de Expedientes Criptográficos SHA-256.

Conecta automáticamente el corpus preparado por https://github.com/julljoll/JullBrain.git
(RAG/normativas_chunks y RAG/Informacion_docling_rag) con el Asistente Jurídico JullAssist.
"""

from __future__ import annotations

import hashlib
import json
import logging
import math
import os
import re
import shutil
import urllib.request
import uuid
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Dict, List, Optional

try:
    import numpy as np
    NUMPY_AVAILABLE = True
except ImportError:
    NUMPY_AVAILABLE = False

from jullbrain_connector import JullBrainConnector, default_jullbrain_connector
from security_forensic import default_audit_logger

logger = logging.getLogger("JullAssist.HybridRAGEngine")


def _tokenize_es(text: str) -> List[str]:
    """Tokenizador jurídico en español con preservación de números de artículos y gacetas."""
    if not text:
        return []
    clean = re.sub(r"[^\w\sáéíóúÁÉÍÓÚñÑ]", " ", text.lower())
    return [t for t in clean.split() if len(t) > 1 or t.isdigit()]


class NotebookIntegrityError(Exception):
    """Excepción lanzada cuando la verificación de firma SHA-256 del expediente falla."""


class ForensicNotebookManager:
    """
    Administrador de Expedientes Jurídicos aislados compatibles con RAG/notebooks_db de JullBrain.
    Verifica criptográficamente el hash SHA-256 de cada cuaderno al abrirlo.
    """

    def __init__(self, storage_dir: Optional[str | Path] = None) -> None:
        base_nb = storage_dir or (default_jullbrain_connector.rag_dir / "notebooks_db")
        self.storage_dir = Path(base_nb).resolve()
        self.storage_dir.mkdir(parents=True, exist_ok=True)
        self.salt = os.getenv("JULLBRAIN_NOTEBOOK_SALT", "JullBrain_Legal_Salt_2026")

    def calculate_notebook_hash(self, notebook_uuid: str, created_utc: str, name: str, user_id: str) -> str:
        raw = f"{notebook_uuid}|{created_utc}|{name}|{user_id}|{self.salt}"
        return hashlib.sha256(raw.encode("utf-8")).hexdigest()

    def create_notebook(self, name: str, description: str = "", user_id: str = "local_user") -> Dict[str, Any]:
        notebook_id = str(uuid.uuid4())
        created_utc = datetime.now(timezone.utc).isoformat()
        sha256_hash = self.calculate_notebook_hash(notebook_id, created_utc, name, user_id)

        notebook_meta = {
            "id": notebook_id,
            "name": name,
            "description": description,
            "user_id": user_id,
            "sha256_hash": sha256_hash,
            "created_at": created_utc,
            "updated_at": created_utc,
            "documents": [],
            "notes": [],
        }

        nb_dir = self.storage_dir / notebook_id
        nb_dir.mkdir(parents=True, exist_ok=True)
        (nb_dir / "metadata.json").write_text(
            json.dumps(notebook_meta, indent=2, ensure_ascii=False),
            encoding="utf-8",
        )

        default_audit_logger.log_event(
            event_type="CREATE_NOTEBOOK",
            user_id=user_id,
            notebook_id=notebook_id,
            action_details={"name": name, "sha256_hash": sha256_hash},
        )
        return notebook_meta

    def verify_and_load_notebook(self, notebook_id: str, user_id: str = "local_user") -> Dict[str, Any]:
        nb_dir = self.storage_dir / notebook_id
        meta_file = nb_dir / "metadata.json"
        if not meta_file.exists():
            raise FileNotFoundError(f"Expediente no encontrado: {notebook_id}")

        notebook_meta = json.loads(meta_file.read_text(encoding="utf-8"))
        expected_hash = notebook_meta.get("sha256_hash")
        computed_hash = self.calculate_notebook_hash(
            notebook_meta["id"],
            notebook_meta["created_at"],
            notebook_meta["name"],
            notebook_meta["user_id"],
        )

        if expected_hash != computed_hash:
            default_audit_logger.log_event(
                event_type="SHA_VERIFICATION_FAILURE",
                user_id=user_id,
                notebook_id=notebook_id,
                severity="CRITICAL",
                action_details={"expected_hash": expected_hash, "computed_hash": computed_hash},
            )
            raise NotebookIntegrityError(
                f"[ALERTA DE SEGURIDAD] La firma SHA-256 del expediente {notebook_id} no coincide."
            )

        return notebook_meta

    def list_notebooks(self, user_id: Optional[str] = None) -> List[Dict[str, Any]]:
        result: List[Dict[str, Any]] = []
        if not self.storage_dir.exists():
            return result
        for item in sorted(self.storage_dir.iterdir()):
            meta_path = item / "metadata.json"
            if meta_path.is_file():
                try:
                    data = json.loads(meta_path.read_text(encoding="utf-8"))
                    if user_id is None or data.get("user_id") == user_id:
                        result.append(data)
                except Exception:
                    continue
        return result


class HybridLegalRAGEngine:
    """
    Motor Híbrido Legal-RAG (BM25 + Vectores 768d IBM Granite Embedding R2 + Fusión RRF + Reranker).
    Indexa en memoria y disco la totalidad del corpus preparado por JullBrain.
    """

    def __init__(self, connector: Optional[JullBrainConnector] = None) -> None:
        self.connector = connector or default_jullbrain_connector
        self.params = self.connector.get_effective_parameters()
        self.ollama_host = os.environ.get("OLLAMA_HOST", "http://localhost:11434").rstrip("/")
        self.embedding_model = self.params["ibm_models"]["embedding_model"]

        self._corpus_chunks: List[Dict[str, Any]] = []
        self._corpus_tokens: List[List[str]] = []
        self._corpus_df: Dict[str, int] = {}
        self._corpus_avgdl: float = 1.0
        self._is_loaded: bool = False

    def ensure_corpus_loaded(self, force_reload: bool = False) -> int:
        """Carga e indexa en memoria todos los fragmentos de JullBrain."""
        if self._is_loaded and not force_reload:
            return len(self._corpus_chunks)

        chunks = self.connector.load_normalized_chunks()
        self._corpus_chunks = chunks
        self._corpus_tokens = []
        self._corpus_df = {}

        for c in chunks:
            searchable = (
                f"{c.get('content', '')} {c.get('article', '')} {c.get('chapter', '')} "
                f"{c.get('nombre_oficial', '')} {c.get('document_id', '')} "
                f"{c.get('category', '')} {c.get('gaceta_oficial', '')}"
            )
            tokens = _tokenize_es(searchable)
            self._corpus_tokens.append(tokens)
            for ut in set(tokens):
                self._corpus_df[ut] = self._corpus_df.get(ut, 0) + 1

        n_docs = len(self._corpus_tokens)
        self._corpus_avgdl = sum(len(d) for d in self._corpus_tokens) / max(1, n_docs)
        self._is_loaded = True

        logger.info("Corpus JullBrain indexado en motor híbrido: %d fragmentos activos.", n_docs)
        return n_docs

    def try_embed_query(self, query: str) -> List[float]:
        """
        Intenta generar el vector 768d de la consulta vía Ollama local (IBM Granite Embedding R2).
        Si el contenedor Ollama aún está en standby o no tiene el modelo cargado, retorna [] sin bloquear.
        """
        payload = json.dumps({"model": self.embedding_model, "prompt": query}).encode("utf-8")
        try:
            req = urllib.request.Request(
                f"{self.ollama_host}/api/embeddings",
                data=payload,
                headers={"Content-Type": "application/json"},
                method="POST",
            )
            with urllib.request.urlopen(req, timeout=1.5) as resp:
                data = json.loads(resp.read().decode("utf-8"))
                emb = data.get("embedding", [])
                if isinstance(emb, list) and len(emb) > 0:
                    return emb
        except Exception:
            pass
        return []

    def bm25_search(
        self,
        query: str,
        category_filter: Optional[str] = None,
        top_k: int = 20,
    ) -> List[Dict[str, Any]]:
        """Búsqueda Léxica Okapi BM25 con bonificación para artículos exactos y Gaceta Oficial."""
        self.ensure_corpus_loaded()
        if not self._corpus_chunks:
            return []

        query_tokens = _tokenize_es(query)
        if not query_tokens:
            return []

        n_docs = len(self._corpus_chunks)
        k1 = 1.5
        b = 0.75
        cat_norm = category_filter.strip().lower() if category_filter and category_filter.lower() != "todas" else None

        # Detectar si la consulta pide un artículo específico (ej. "artículo 15" o "art 4")
        art_num_match = re.search(r"art(?:[ií]culo|\.)?\s*(\d+)", query, re.IGNORECASE)
        requested_art_num = art_num_match.group(1) if art_num_match else None

        scored: List[Dict[str, Any]] = []
        for idx, (chunk, tokens) in enumerate(zip(self._corpus_chunks, self._corpus_tokens)):
            if cat_norm and chunk.get("category", "").lower() != cat_norm:
                continue

            doc_len = len(tokens)
            if doc_len == 0:
                continue

            tf_map: Dict[str, int] = {}
            for t in tokens:
                tf_map[t] = tf_map.get(t, 0) + 1

            score = 0.0
            for qt in query_tokens:
                tf = tf_map.get(qt, 0)
                if tf == 0:
                    continue
                n_q = self._corpus_df.get(qt, 0)
                idf = math.log((n_docs - n_q + 0.5) / (n_q + 0.5) + 1.0)
                denom = tf + k1 * (1.0 - b + b * (doc_len / self._corpus_avgdl))
                score += idf * (tf * (k1 + 1.0)) / max(1e-6, denom)

            if score <= 0:
                continue

            # Bonificación por coincidencia exacta de número de artículo
            art_field = str(chunk.get("article", "")).lower()
            if requested_art_num and re.search(rf"\b{requested_art_num}\b", art_field):
                score += 4.5
            elif any(qt in art_field for qt in query_tokens):
                score += 1.5

            # Bonificación por coincidencia en nombre oficial o documento
            doc_title = f"{chunk.get('nombre_oficial', '')} {chunk.get('document_id', '')}".lower()
            title_hits = sum(1 for qt in query_tokens if len(qt) > 3 and qt in doc_title)
            score += title_hits * 0.8

            item = dict(chunk)
            item["bm25_score"] = round(score, 4)
            scored.append(item)

        scored.sort(key=lambda x: x["bm25_score"], reverse=True)
        return scored[:top_k]

    def vector_search(
        self,
        query_vector: List[float],
        category_filter: Optional[str] = None,
        top_k: int = 20,
    ) -> List[Dict[str, Any]]:
        """Búsqueda Vectorial k-NN por similitud coseno sobre embeddings 768d de IBM Granite R2."""
        if not query_vector or not NUMPY_AVAILABLE:
            return []

        self.ensure_corpus_loaded()
        cat_norm = category_filter.strip().lower() if category_filter and category_filter.lower() != "todas" else None

        candidates = []
        vectors = []
        for c in self._corpus_chunks:
            if cat_norm and c.get("category", "").lower() != cat_norm:
                continue
            emb = c.get("embedding")
            if isinstance(emb, list) and len(emb) == len(query_vector):
                candidates.append(c)
                vectors.append(emb)

        if not candidates:
            return []

        try:
            q_vec = np.array(query_vector, dtype=np.float32)
            q_norm = np.linalg.norm(q_vec)
            if q_norm == 0:
                return []
            q_vec = q_vec / q_norm

            mat = np.array(vectors, dtype=np.float32)
            norms = np.linalg.norm(mat, axis=1, keepdims=True)
            norms[norms == 0] = 1e-10
            mat_norm = mat / norms

            sims = np.dot(mat_norm, q_vec)
            top_idx = np.argsort(sims)[::-1][:top_k]

            results: List[Dict[str, Any]] = []
            for i in top_idx:
                sim_val = float(sims[i])
                if sim_val > 0.05:
                    item = dict(candidates[i])
                    item["vector_score"] = round(sim_val, 4)
                    results.append(item)
            return results
        except Exception as e:
            logger.warning("Error en vector_search: %s", e)
            return []

    def hybrid_search(
        self,
        query: str,
        category_filter: Optional[str] = None,
        top_k: int = 20,
        rrf_k: int = 60,
    ) -> List[Dict[str, Any]]:
        """
        Ejecuta el flujo completo de recuperación de JullBrain:
        1. BM25 Léxico (con boost de Artículo y Gaceta Oficial)
        2. Vector k-NN (IBM Granite Embedding R2 768d)
        3. Reciprocal Rank Fusion (RRF, k=60)
        4. Reranker Jurídico (Superposición léxico-semántica y densidad normativa)
        """
        bm25_hits = self.bm25_search(query, category_filter=category_filter, top_k=top_k)
        q_vec = self.try_embed_query(query)
        vec_hits = self.vector_search(q_vec, category_filter=category_filter, top_k=top_k) if q_vec else []

        rrf_scores: Dict[str, float] = {}
        doc_map: Dict[str, Dict[str, Any]] = {}

        for rank, doc in enumerate(bm25_hits):
            cid = doc["chunk_id"]
            doc_map[cid] = doc
            rrf_scores[cid] = rrf_scores.get(cid, 0.0) + (1.0 / (rrf_k + rank + 1))

        for rank, doc in enumerate(vec_hits):
            cid = doc["chunk_id"]
            if cid not in doc_map:
                doc_map[cid] = doc
            rrf_scores[cid] = rrf_scores.get(cid, 0.0) + (1.0 / (rrf_k + rank + 1))

        query_terms = set(_tokenize_es(query))
        merged: List[Dict[str, Any]] = []

        for cid, rrf_val in rrf_scores.items():
            doc = dict(doc_map[cid])
            content_low = str(doc.get("content", "")).lower()
            art_low = str(doc.get("article", "")).lower()
            overlap = sum(1 for t in query_terms if len(t) > 2 and t in content_low)
            art_bonus = 0.25 if any(t in art_low for t in query_terms if t.isdigit()) else 0.0
            bm25_norm = min(0.35, float(doc.get("bm25_score", 0.0)) * 0.025)

            # Normalizar reranker_score en escala [0.65 - 0.99] para trazabilidad clara
            rerank_score = min(0.99, round(0.60 + (rrf_val * 6.0) + (overlap * 0.03) + art_bonus + bm25_norm, 4))
            doc["rrf_score"] = round(rrf_val, 5)
            doc["reranker_score"] = rerank_score
            merged.append(doc)

        merged.sort(key=lambda x: (x["reranker_score"], x.get("bm25_score", 0.0)), reverse=True)
        return merged[:top_k]


default_notebook_manager = ForensicNotebookManager()
default_hybrid_rag_engine = HybridLegalRAGEngine()

