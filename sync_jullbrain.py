"""
sync_jullbrain.py — Sincronizador y Validador del Núcleo JullBrain -> JullAssist
Permite:
  1. Verificar la conexión directa con ../JullBrain/RAG o clonar https://github.com/julljoll/JullBrain.git
  2. Sincronizar pipeline_config.json y el inventario de normativas Markdown y Chunks JSON.
  3. Sellar con SHA-256 la bóveda local de modelos IA (IBM Granite + Microsoft Phi-4).
"""

from __future__ import annotations

import argparse
import json
import shutil
import subprocess
from pathlib import Path
from typing import Any, Dict

from hybrid_rag_engine import default_hybrid_rag_engine
from jullbrain_connector import default_jullbrain_connector
from security_forensic import default_audit_logger, seal_and_verify_model_vault

BASE_DIR = Path(__file__).resolve().parent
JULLBRAIN_GIT_URL = "https://github.com/julljoll/JullBrain.git"


def sync_or_verify_jullbrain(clone_if_missing: bool = False, copy_to_local_rag: bool = False) -> Dict[str, Any]:
    sibling_jb = BASE_DIR.parent / "JullBrain"

    if not sibling_jb.exists() and clone_if_missing:
        print(f"[SYNC] Clonando {JULLBRAIN_GIT_URL} en {sibling_jb}...")
        subprocess.run(["git", "clone", "--depth", "1", JULLBRAIN_GIT_URL, str(sibling_jb)], check=True)

    inventory = default_jullbrain_connector.scan_corpus_inventory()
    chunks_count = default_hybrid_rag_engine.ensure_corpus_loaded(force_reload=True)

    if copy_to_local_rag and sibling_jb.exists():
        src_rag = sibling_jb / "RAG"
        dst_rag = BASE_DIR / "RAG"
        for subdir in ("Informacion_docling_rag", "normativas_chunks", "notebooks_db"):
            s = src_rag / subdir
            d = dst_rag / subdir
            if s.exists() and s.resolve() != d.resolve():
                shutil.copytree(s, d, dirs_exist_ok=True)

    vault_seal = seal_and_verify_model_vault(default_jullbrain_connector.modelos_ia_dir, update_seal=True)

    default_audit_logger.log_event(
        event_type="SYNC_JULLBRAIN_CORPUS",
        action_details={
            "rag_dir": inventory["rag_dir"],
            "markdown_docs": inventory["markdown_documents_count"],
            "chunk_files": inventory["chunk_files_count"],
            "indexed_chunks": chunks_count,
            "vault_status": vault_seal["status"],
        },
    )

    return {
        "status": "ok",
        "upstream_repo": JULLBRAIN_GIT_URL,
        "inventory": inventory,
        "indexed_chunks": chunks_count,
        "effective_parameters": default_jullbrain_connector.get_effective_parameters(),
        "vault_seal": vault_seal,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description="Sincronizador JullBrain -> JullAssist")
    parser.add_argument("--clone", action="store_true", help="Clona JullBrain desde GitHub si no existe localmente")
    parser.add_argument("--copy-local", action="store_true", help="Copia los artefactos RAG al directorio ./RAG local")
    args = parser.parse_args()

    report = sync_or_verify_jullbrain(clone_if_missing=args.clone, copy_to_local_rag=args.copy_local)
    print(json.dumps(report, indent=2, ensure_ascii=False))

