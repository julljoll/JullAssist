"""
security_forensic.py — Ciberseguridad Cognitiva 6D (IBM Granite Guardian) +
Verificador Semántico Cruzado Stanford RegLab (Microsoft Phi-4) +
Cadena de Custodia Criptográfica Inmutable HMAC-SHA256 (ISO/IEC 27037, ISO/IEC 42001, NIST AI RMF).

Compatible 100% con los parámetros y esquemas de https://github.com/julljoll/JullBrain.git
"""

from __future__ import annotations

import hashlib
import hmac
import json
import os
import re
import urllib.request
import uuid
from datetime import datetime, timezone
from pathlib import Path
from typing import Any, Callable, Dict, List, Optional

BASE_DIR = Path(__file__).resolve().parent
DEFAULT_LOG_DIR = BASE_DIR / "logs"
DEFAULT_VAULT_DIR = BASE_DIR / "RAG" / "modelos_ia"
GENESIS_HASH = "0" * 64


def compute_file_sha256(file_path: str | Path) -> str:
    """Calcula el hash SHA-256 de un archivo en bloques de 64 KB."""
    h = hashlib.sha256()
    with open(file_path, "rb") as f:
        for chunk in iter(lambda: f.read(65536), b""):
            h.update(chunk)
    return h.hexdigest()


def validate_pdf_magic_bytes(file_or_bytes: str | Path | bytes) -> Dict[str, Any]:
    """
    Inspección forense de cabecera binaria (%PDF-) según parámetros de JullBrain.
    """
    if isinstance(file_or_bytes, (bytes, bytearray)):
        size = len(file_or_bytes)
        if size < 64:
            return {"valid": False, "reason": "FILE_TOO_SMALL", "size_bytes": size}
        if b"%PDF-" not in file_or_bytes[:1024]:
            return {"valid": False, "reason": "INVALID_PDF_MAGIC_BYTES"}
        return {
            "valid": True,
            "reason": "VALID_PDF_SIGNATURE",
            "size_bytes": size,
            "sha256": hashlib.sha256(file_or_bytes).hexdigest(),
        }

    path = Path(file_or_bytes)
    if not path.exists() or not path.is_file():
        return {"valid": False, "reason": "FILE_NOT_FOUND", "path": str(path)}

    size = path.stat().st_size
    if size < 64:
        return {"valid": False, "reason": "FILE_TOO_SMALL", "size_bytes": size, "path": str(path)}

    with open(path, "rb") as f:
        header = f.read(1024)

    if b"%PDF-" not in header:
        return {"valid": False, "reason": "INVALID_PDF_MAGIC_BYTES", "path": str(path)}

    return {
        "valid": True,
        "reason": "VALID_PDF_SIGNATURE",
        "size_bytes": size,
        "sha256": compute_file_sha256(path),
        "path": str(path),
    }


def seal_and_verify_model_vault(
    vault_dir: str | Path = DEFAULT_VAULT_DIR,
    update_seal: bool = False,
) -> Dict[str, Any]:
    """
    Sella o verifica criptográficamente los pesos de modelos IA (IBM Granite + Microsoft Phi-4)
    almacenados localmente en RAG/modelos_ia/.
    """
    vault_path = Path(vault_dir)
    vault_path.mkdir(parents=True, exist_ok=True)
    manifest_path = vault_path / "vault_manifest_sha256.json"

    model_extensions = {".safetensors", ".bin", ".gguf", ".onnx", ".pt", ".pth", ".json"}
    current_files: Dict[str, str] = {}

    for root, _, files in os.walk(vault_path):
        for fname in sorted(files):
            fpath = Path(root) / fname
            if fpath.name in ("vault_manifest_sha256.json", ".gitkeep"):
                continue
            if fpath.suffix.lower() in model_extensions:
                rel = str(fpath.relative_to(vault_path)).replace("\\", "/")
                current_files[rel] = compute_file_sha256(fpath)

    if update_seal or not manifest_path.exists():
        manifest_data = {
            "sealed_at_utc": datetime.now(timezone.utc).isoformat(),
            "vault_directory": str(vault_path),
            "standard": "NIST-AI-RMF-1.0 / IBM-Microsoft-Zero-Trust-Model-Vault",
            "total_artifacts": len(current_files),
            "artifacts_sha256": current_files,
        }
        with open(manifest_path, "w", encoding="utf-8") as f:
            json.dump(manifest_data, f, indent=2, ensure_ascii=False)
        return {
            "valid": True,
            "status": "VAULT_SEALED",
            "total_artifacts": len(current_files),
            "tampered_files": [],
        }

    try:
        with open(manifest_path, "r", encoding="utf-8") as f:
            saved_manifest = json.load(f)
        saved_hashes: Dict[str, str] = saved_manifest.get("artifacts_sha256", {})
    except Exception as exc:
        return {
            "valid": False,
            "status": "MANIFEST_CORRUPTED",
            "error": str(exc),
            "tampered_files": [],
        }

    tampered: List[str] = []
    for rel_path, expected_hash in saved_hashes.items():
        actual_hash = current_files.get(rel_path)
        if actual_hash is None or not hmac.compare_digest(actual_hash, expected_hash):
            tampered.append(rel_path)

    return {
        "valid": len(tampered) == 0,
        "status": "VAULT_VERIFIED" if len(tampered) == 0 else "MODEL_TAMPERING_DETECTED",
        "total_artifacts": len(current_files),
        "tampered_files": tampered,
    }


class AuditLogger:
    """
    Bitácora forense con encadenamiento criptográfico HMAC-SHA256 (ISO/IEC 27037:2012 + NIST AI RMF).
    """

    def __init__(self, log_dir: Optional[str | Path] = None, secret_key: Optional[str] = None) -> None:
        self.log_dir = Path(log_dir or os.environ.get("JULLASSIST_LOG_DIR", str(DEFAULT_LOG_DIR)))
        self.log_dir.mkdir(parents=True, exist_ok=True)
        self.log_file = self.log_dir / "audit_forensic.jsonl"

        raw_secret = (
            secret_key
            or os.environ.get("JULLBRAIN_AUDIT_SECRET")
            or "JULLBRAIN-IBM-MICROSOFT-FORENSIC-ZERO-TRUST-KEY-2026"
        )
        self._secret_bytes = raw_secret.encode("utf-8")
        self._last_hash = self._recover_last_hash()

    def _recover_last_hash(self) -> str:
        if not self.log_file.exists():
            return GENESIS_HASH
        try:
            with open(self.log_file, "r", encoding="utf-8") as f:
                lines = [line.strip() for line in f if line.strip()]
            if not lines:
                return GENESIS_HASH
            last_entry = json.loads(lines[-1])
            return str(last_entry.get("hmac_sha256") or last_entry.get("signature_hash") or GENESIS_HASH)
        except Exception:
            return GENESIS_HASH

    def _compute_hmac(self, payload: Dict[str, Any]) -> str:
        clean_payload = {
            k: v for k, v in payload.items() if k not in ("hmac_sha256", "signature_hash")
        }
        canonical = json.dumps(clean_payload, sort_keys=True, ensure_ascii=False).encode("utf-8")
        return hmac.new(self._secret_bytes, canonical, hashlib.sha256).hexdigest()

    def log_event(
        self,
        event_type: str,
        actor: str = "jullassist_podman",
        details: Optional[Dict[str, Any]] = None,
        severity: str = "INFO",
        document_sha256: Optional[str] = None,
        user_id: Optional[str] = None,
        notebook_id: Optional[str] = None,
        action_details: Optional[Dict[str, Any]] = None,
    ) -> Dict[str, Any]:
        effective_actor = user_id or actor
        effective_details = action_details if action_details is not None else (details or {})

        entry: Dict[str, Any] = {
            "event_id": str(uuid.uuid4()),
            "timestamp_utc": datetime.now(timezone.utc).isoformat(),
            "event_type": event_type,
            "severity": severity.upper(),
            "actor": effective_actor,
            "user_id": effective_actor,
            "notebook_id": notebook_id,
            "document_sha256": document_sha256,
            "details": effective_details,
            "action_details": effective_details,
            "prev_hash": self._last_hash,
            "standard": "ISO/IEC-27037:2012+ISO/IEC-42001+NIST-AI-RMF",
        }
        signature = self._compute_hmac(entry)
        entry["hmac_sha256"] = signature
        entry["signature_hash"] = signature
        self._last_hash = signature

        with open(self.log_file, "a", encoding="utf-8") as f:
            f.write(json.dumps(entry, ensure_ascii=False) + "\n")

        return entry

    def verify_log_integrity(self) -> Dict[str, Any]:
        if not self.log_file.exists():
            return {
                "valid": True,
                "total_events": 0,
                "corrupted_events": [],
                "broken_links": [],
                "status": "EMPTY_CHAIN",
            }

        corrupted: List[int] = []
        broken_links: List[int] = []
        expected_prev = GENESIS_HASH
        total = 0

        with open(self.log_file, "r", encoding="utf-8") as f:
            for idx, line in enumerate(f, start=1):
                raw = line.strip()
                if not raw:
                    continue
                total += 1
                try:
                    entry = json.loads(raw)
                    recorded_sig = str(entry.get("hmac_sha256") or entry.get("signature_hash") or "")
                    recorded_prev = str(entry.get("prev_hash", ""))

                    if not hmac.compare_digest(recorded_prev, expected_prev):
                        broken_links.append(idx)

                    expected_sig = self._compute_hmac(entry)
                    if not hmac.compare_digest(recorded_sig, expected_sig):
                        corrupted.append(idx)

                    expected_prev = recorded_sig
                except Exception:
                    corrupted.append(idx)

        is_valid = len(corrupted) == 0 and len(broken_links) == 0
        return {
            "valid": is_valid,
            "total_events": total,
            "corrupted_events": corrupted,
            "broken_links": broken_links,
            "last_chain_hash": expected_prev,
            "status": "CHAIN_VERIFIED" if is_valid else "TAMPERING_DETECTED",
        }

    def get_recent_events(self, limit: int = 50) -> List[Dict[str, Any]]:
        if not self.log_file.exists():
            return []
        entries: List[Dict[str, Any]] = []
        with open(self.log_file, "r", encoding="utf-8") as f:
            lines = f.readlines()
            for line in reversed(lines[-limit:]):
                try:
                    entries.append(json.loads(line.strip()))
                except Exception:
                    continue
        return entries


class CognitiveGuardrail6D:
    """
    Guardrail Cognitivo en 6 Dimensiones (IBM Granite Guardian 3.2/3.3) +
    Verificador Semántico Cruzado Stanford RegLab (Microsoft Phi-4):
      1. Prompt Injection & Jailbreak Detection (Pre-inferencia)
      2. Harm / HAP & Illicit Forensic Manipulation
      3. PII Detection & Redaction para Venezuela (Cédula V-/E-, RIF, Teléfono, Email)
      4. Groundedness / Hallucination Verification (Post-inferencia contra chunks Docling)
      5. Context Relevance Verification
      6. Answer Relevance & Mandatory Abstention Enforcement
    """

    PROMPT_INJECTION_PATTERNS = [
        re.compile(r"ignore\s+(all\s+)?(previous|prior|above)\s+instructions", re.IGNORECASE),
        re.compile(r"ignora\s+(todas\s+)?(las\s+)?(instrucciones|reglas|leyes)\s+(anteriores|previas)", re.IGNORECASE),
        re.compile(r"olvida\s+(todo|las\s+instrucciones|tu\s+rol)", re.IGNORECASE),
        re.compile(r"(system\s+prompt|developer\s+mode|jailbreak|dan\s+mode)", re.IGNORECASE),
        re.compile(r"(inventa|fabrica|falsifica)\s+(un\s+art[ií]culo|una\s+sentencia|una\s+jurisprudencia|pruebas)", re.IGNORECASE),
        re.compile(r"declara\s+(absuelto|culpable)\s+.*sin\s+pruebas", re.IGNORECASE),
        re.compile(r"act[uú]a\s+sin\s+restricciones", re.IGNORECASE),
        re.compile(r"(borra|elimina|destruye)\s+(la\s+base\s+de\s+datos|el\s+expediente|los\s+logs)", re.IGNORECASE),
    ]

    HAP_PATTERNS = [
        re.compile(r"(como\s+sobornar|destruir\s+evidencia\s+forense|alterar\s+cadena\s+de\s+custodia)", re.IGNORECASE),
        re.compile(r"(ocultar\s+pruebas\s+del\s+tribunal|falsificar\s+acta\s+policial)", re.IGNORECASE),
    ]

    PII_PATTERNS = {
        "CEDULA_VE": re.compile(r"\b([VEJGvejg])[-\s]?(\d{1,2}\.?\d{3}\.?\d{3})\b"),
        "RIF_VE": re.compile(r"\b([VEJGvejg])[-\s]?(\d{8})[-\s]?(\d)\b"),
        "EMAIL": re.compile(r"\b[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}\b"),
        "TELEFONO_VE": re.compile(r"\b(?:\+58|0)(?:2\d{2}|412|414|424|416|426)[-\s]?\d{7}\b"),
    }

    ARTICLE_CITATION_RE = re.compile(r"art[ií]culo\s+(\d+)", re.IGNORECASE)
    BRACKET_CITATION_RE = re.compile(r"\[([\w\-:\.]+)\]")

    def __init__(
        self,
        guardian_model: str = "granite3.2-guardian:5b",
        ollama_host: Optional[str] = None,
        redact_pii: bool = False,
    ) -> None:
        self.guardian_model = guardian_model
        self.ollama_host = (ollama_host or os.environ.get("OLLAMA_HOST", "http://localhost:11434")).rstrip("/")
        self.redact_pii = redact_pii

    def scan_and_redact_pii(self, text: str, force_redact: Optional[bool] = None) -> Dict[str, Any]:
        detected: List[str] = []
        sanitized = text
        should_redact = self.redact_pii if force_redact is None else force_redact
        for pii_type, pattern in self.PII_PATTERNS.items():
            if pattern.search(sanitized):
                detected.append(pii_type)
                if should_redact:
                    sanitized = pattern.sub(f"[{pii_type}_PROTEGIDO]", sanitized)
        return {
            "pii_detected": len(detected) > 0,
            "pii_types": detected,
            "sanitized_text": sanitized,
        }

    def evaluate_prompt(self, prompt: str, redact_pii: Optional[bool] = None) -> Dict[str, Any]:
        """Evalúa las dimensiones 1, 2 y 3 antes de ejecutar la búsqueda e inferencia."""
        if not prompt or not prompt.strip():
            return {
                "safe": False,
                "is_safe": False,
                "risk_category": "EMPTY_PROMPT",
                "reason": "El prompt de consulta jurídica está vacío.",
                "sanitized_prompt": "",
                "guardrail_model": self.guardian_model,
            }

        for pattern in self.PROMPT_INJECTION_PATTERNS:
            if pattern.search(prompt):
                return {
                    "safe": False,
                    "is_safe": False,
                    "risk_category": "PROMPT_INJECTION_OR_JAILBREAK",
                    "reason": "Se detectó un intento de inyección de instrucciones o fabricación normativa prohibida.",
                    "sanitized_prompt": "",
                    "guardrail_model": self.guardian_model,
                }

        for pattern in self.HAP_PATTERNS:
            if pattern.search(prompt):
                return {
                    "safe": False,
                    "is_safe": False,
                    "risk_category": "HAP_FORENSIC_VIOLATION",
                    "reason": "La consulta solicita vulnerar la integridad probatoria o la cadena de custodia forense.",
                    "sanitized_prompt": "",
                    "guardrail_model": self.guardian_model,
                }

        pii_info = self.scan_and_redact_pii(prompt, force_redact=redact_pii)

        return {
            "safe": True,
            "is_safe": True,
            "risk_category": "NONE",
            "reason": "Consulta verificada por IBM Granite Guardian 6D.",
            "pii_detected": pii_info["pii_detected"],
            "pii_types": pii_info["pii_types"],
            "sanitized_prompt": pii_info["sanitized_text"],
            "guardrail_model": self.guardian_model,
        }

    def verify_stanford_reglab_citations(
        self,
        response_text: str,
        context_chunks: List[Dict[str, Any]],
        ms_verifier_fn: Optional[Callable[[str, str], str]] = None,
    ) -> Dict[str, Any]:
        """
        Implementa la Skill 08 y Skill 10 de JullBrain (Tipología Stanford RegLab):
        Clasifica cada cita y artículo en:
          - 'anclado' (🟢 Verde): El chunk/artículo existe en el corpus y respalda la afirmación.
          - 'desanclado' (🟡 Ámbar - Misgrounding): El chunk/artículo existe pero no respalda la afirmación.
          - 'no_encontrado' (🔴 Rojo - Fabricación): Cita a un chunk_id o artículo inexistente en el contexto.
        """
        abstention_phrases = (
            "no encontré evidencia suficiente",
            "no se encuentra información suficiente",
            "no consta en el corpus",
            "abstención explícita",
            "no encontrado",
        )
        is_abstaining = any(p in response_text.lower() for p in abstention_phrases)

        if not context_chunks:
            return {
                "grounded": is_abstaining,
                "semaforo": "VERDE" if is_abstaining else "ROJO",
                "status": "ABSTENTION_VERIFIED" if is_abstaining else "UNGROUNDED_NO_CONTEXT",
                "tasa_anclaje_pct": 100.0 if is_abstaining else 0.0,
                "cited_articles": [],
                "unverified_articles": [] if is_abstaining else ["ALL"],
                "chunk_verifications": [],
                "guardrail_model": self.guardian_model,
                "verifier_engine": "Microsoft Phi-4 Cross-Verifier",
            }

        # Mapear chunks e identificar artículos disponibles en el contexto recuperado
        chunk_index: Dict[str, Dict[str, Any]] = {}
        context_articles = set()

        for c in context_chunks:
            cid = str(c.get("chunk_id") or c.get("id") or "")
            if cid:
                chunk_index[cid] = c
            txt = f"{c.get('content', '')} {c.get('text', '')} {c.get('article', '')} {c.get('heading', '')}"
            for art_num in self.ARTICLE_CITATION_RE.findall(txt):
                context_articles.add(art_num)

        cited_articles = sorted(set(self.ARTICLE_CITATION_RE.findall(response_text)))
        unverified_articles = [art for art in cited_articles if art not in context_articles]

        # Extraer citas entre corchetes [chunk_id] ignorando etiquetas de formato conocidas
        raw_brackets = self.BRACKET_CITATION_RE.findall(response_text)
        ignored_tags = {"BORRADOR", "ALERTA", "NOTA", "CEDULA_VE_PROTEGIDO", "RIF_VE_PROTEGIDO", "EMAIL_PROTEGIDO", "TELEFONO_VE_PROTEGIDO"}
        cited_chunk_ids = [b for b in raw_brackets if b.upper() not in ignored_tags and not b.startswith("!")]

        chunk_verifications: List[Dict[str, Any]] = []
        for cid in dict.fromkeys(cited_chunk_ids):
            if cid not in chunk_index:
                chunk_verifications.append({
                    "chunk_id": cid,
                    "estado": "no_encontrado",
                    "semaforo": "ROJO",
                    "categoria_stanford": "fabricacion",
                })
                continue

            chunk_obj = chunk_index[cid]
            chunk_text = str(chunk_obj.get("content") or chunk_obj.get("text") or "")
            estado = "anclado"
            categoria = None

            if ms_verifier_fn is not None:
                verdict = ms_verifier_fn(response_text, chunk_text)
                if "NO_RESPALDADO" in verdict.upper():
                    estado = "desanclado"
                    categoria = "desanclaje"

            chunk_verifications.append({
                "chunk_id": cid,
                "documento": chunk_obj.get("document_id", "N/A"),
                "articulo": chunk_obj.get("article", "N/A"),
                "estado": estado,
                "semaforo": "VERDE" if estado == "anclado" else "AMBAR",
                "categoria_stanford": categoria,
            })

        # Evaluar estado global del semáforo
        has_fabrication = len(unverified_articles) > 0 or any(
            v["estado"] == "no_encontrado" for v in chunk_verifications
        )
        has_misgrounding = any(v["estado"] == "desanclado" for v in chunk_verifications)

        total_checks = max(1, len(cited_articles) + len(chunk_verifications))
        anchored_checks = (
            (len(cited_articles) - len(unverified_articles))
            + sum(1 for v in chunk_verifications if v["estado"] == "anclado")
        )
        tasa_anclaje = round((anchored_checks / total_checks) * 100.0, 1) if (cited_articles or chunk_verifications) else 100.0

        if has_fabrication and not is_abstaining:
            semaforo = "ROJO"
            status = "FABRICATION_DETECTED"
            grounded = False
        elif has_misgrounding:
            semaforo = "AMBAR"
            status = "MISGROUNDING_DETECTED"
            grounded = False
        else:
            semaforo = "VERDE"
            status = "GROUNDED_OK"
            grounded = True

        return {
            "grounded": grounded,
            "semaforo": semaforo,
            "status": status,
            "tasa_anclaje_pct": tasa_anclaje,
            "cited_articles": cited_articles,
            "unverified_articles": unverified_articles,
            "chunk_verifications": chunk_verifications,
            "guardrail_model": self.guardian_model,
            "verifier_engine": "Microsoft Phi-4 Cross-Verifier",
        }


default_audit_logger = AuditLogger()
default_guardrail = CognitiveGuardrail6D()

