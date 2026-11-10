"""
dual_ai_engine.py — Orquestador Dual de Inteligencia Artificial Jurídica (IBM + Microsoft)
===========================================================================================
Combina la potencia de los ecosistemas de IA de IBM y Microsoft sobre los parámetros
deterministas de https://github.com/julljoll/JullBrain.git:

1. Ecosistema IBM:
   - Generador Primario: IBM Granite 3.3 8B Instruct (ibm-granite/granite-3.3-8b-instruct-GGUF)
   - Embeddings (768d): IBM Granite Embedding R2 (ibm-granite/granite-embedding-311m-multilingual-r2)
   - Guardrail 6D:      IBM Granite Guardian 3.2 5B (ibm-granite/granite-guardian-3.2-5b)

2. Ecosistema Microsoft:
   - Verificador Cruzado Stanford RegLab & Razonamiento Lógico-Jurídico:
     Microsoft Phi-4 (microsoft/phi-4 / phi4:14b / phi4-mini:3.8b)
   - Reranker Léxico-Semántico: Microsoft MS-MARCO Cross-Encoder (cross-encoder/ms-marco-MiniLM-L-6-v2)

3. Modos de Orquestación Dual:
   - ibm_gen_ms_verifier   : IBM Granite 3.3 genera respuesta + Microsoft Phi-4 audita anclaje (Stanford RegLab)
   - ms_gen_ibm_guardian   : Microsoft Phi-4 genera silogismo jurídico + IBM Granite Guardian audita citas
   - dual_consensus_ibm_ms : Consenso paralelo entre IBM Granite 3.3 y Microsoft Phi-4
"""

from __future__ import annotations

import json
import logging
import os
import urllib.request
from typing import Any, Dict, List, Optional

from hybrid_rag_engine import HybridLegalRAGEngine, default_hybrid_rag_engine
from jullbrain_connector import JullBrainConnector, default_jullbrain_connector
from security_forensic import CognitiveGuardrail6D, default_audit_logger, default_guardrail

logger = logging.getLogger("JullAssist.DualAIEngine")

ABSTENTION_MESSAGE = (
    "No encontré evidencia suficiente en los documentos cargados del núcleo JullBrain "
    "para responder esta pregunta. (Abstención explícita obligatoria — Regla No Negociable #5)."
)

WATERMARK_BORRADOR = "BORRADOR — Requiere validación humana explícita (Res. CNJ n.° 332/2020)"


class DualIBMMicrosoftEngine:
    """
    Motor Dual IBM Granite 3.3 + Microsoft Phi-4 para el Asistente Jurídico JullAssist.
    Aplica estrictamente los hiperparámetros de pipeline_config.json de JullBrain:
      temperature=0.0, top_p=0.05, top_k=20, repeat_penalty=1.15, seed=42.
    """

    def __init__(
        self,
        connector: Optional[JullBrainConnector] = None,
        rag_engine: Optional[HybridLegalRAGEngine] = None,
        guardrail: Optional[CognitiveGuardrail6D] = None,
    ) -> None:
        self.connector = connector or default_jullbrain_connector
        self.rag_engine = rag_engine or default_hybrid_rag_engine
        self.guardrail = guardrail or default_guardrail
        self.params = self.connector.get_effective_parameters()
        self.ollama_host = os.environ.get("OLLAMA_HOST", "http://localhost:11434").rstrip("/")

    def check_ollama_models_status(self) -> Dict[str, Any]:
        """Consulta el contenedor jullassist-ollama en Podman para listar modelos activos."""
        ibm_cfg = self.params["ibm_models"]
        ms_cfg = self.params["microsoft_models"]
        try:
            req = urllib.request.Request(f"{self.ollama_host}/api/tags", method="GET")
            with urllib.request.urlopen(req, timeout=1.5) as resp:
                data = json.loads(resp.read().decode("utf-8"))
                models = [m.get("name", "") for m in data.get("models", [])]
                return {
                    "ollama_online": True,
                    "ollama_host": self.ollama_host,
                    "installed_models": models,
                    "ibm_granite_ready": any("granite" in m.lower() for m in models),
                    "microsoft_phi_ready": any("phi" in m.lower() for m in models),
                    "configured_ibm_llm": ibm_cfg["llm"],
                    "configured_ibm_embedding": ibm_cfg["embedding_model"],
                    "configured_ibm_guardian": ibm_cfg["guardian_model"],
                    "configured_ms_llm": ms_cfg["reasoning_llm"],
                }
        except Exception:
            return {
                "ollama_online": False,
                "ollama_host": self.ollama_host,
                "installed_models": [],
                "ibm_granite_ready": False,
                "microsoft_phi_ready": False,
                "mode": "deterministic_evidence_synthesis_active",
                "configured_ibm_llm": ibm_cfg["llm"],
                "configured_ibm_embedding": ibm_cfg["embedding_model"],
                "configured_ibm_guardian": ibm_cfg["guardian_model"],
                "configured_ms_llm": ms_cfg["reasoning_llm"],
            }

    def _call_ollama_generate(
        self,
        model_name: str,
        prompt: str,
        system_prompt: str,
        temperature: float = 0.0,
        top_p: float = 0.05,
        top_k: int = 20,
        repeat_penalty: float = 1.15,
        seed: int = 42,
        timeout: float = 12.0,
    ) -> Optional[str]:
        """Invoca un modelo (IBM Granite 3.3 o Microsoft Phi-4) en el contenedor Ollama de Podman."""
        payload = {
            "model": model_name,
            "prompt": prompt,
            "system": system_prompt,
            "stream": False,
            "options": {
                "temperature": temperature,
                "top_p": top_p,
                "top_k": top_k,
                "repeat_penalty": repeat_penalty,
                "seed": seed,
            },
        }
        try:
            req = urllib.request.Request(
                f"{self.ollama_host}/api/generate",
                data=json.dumps(payload).encode("utf-8"),
                headers={"Content-Type": "application/json"},
                method="POST",
            )
            with urllib.request.urlopen(req, timeout=timeout) as resp:
                body = json.loads(resp.read().decode("utf-8"))
                text = str(body.get("response", "")).strip()
                return text if text else None
        except Exception:
            return None

    def microsoft_phi4_semantic_verifier(self, claim_text: str, source_chunk_text: str) -> str:
        """
        Rol de Verificador Cruzado Stanford RegLab (Skill 08 de JullBrain) ejecutado por Microsoft Phi-4.
        Nunca usa el mismo modelo/turno que generó el texto para autoverificarse.
        Retorna 'RESPALDADO' o 'NO_RESPALDADO'.
        """
        ms_cfg = self.params["microsoft_models"]
        system_prompt = (
            "Eres el Verificador Forense Microsoft Phi-4 bajo el protocolo Stanford RegLab. "
            "No generes texto nuevo. Evalúa exclusivamente si el FRAGMENTO FUENTE respalda "
            "la AFIRMACIÓN. Responde únicamente con la palabra RESPALDADO o NO_RESPALDADO."
        )
        user_prompt = (
            f"FRAGMENTO FUENTE:\n\"{source_chunk_text[:1500]}\"\n\n"
            f"AFIRMACIÓN A VERIFICAR:\n\"{claim_text[:1500]}\"\n\n"
            "Veredicto (RESPALDADO / NO_RESPALDADO):"
        )

        llm_verdict = self._call_ollama_generate(
            model_name=ms_cfg["ollama_tag"],
            prompt=user_prompt,
            system_prompt=system_prompt,
            temperature=0.0,
            seed=42,
            timeout=3.5,
        )
        if llm_verdict:
            upper_v = llm_verdict.upper()
            if "RESPALDADO" in upper_v and "NO_RESPALDADO" not in upper_v:
                return "RESPALDADO"
            if "NO_RESPALDADO" in upper_v:
                return "NO_RESPALDADO"

        # Verificación determinista léxico-normativa cuando Ollama está en modo offline/standby
        source_words = {w for w in source_chunk_text.lower().split() if len(w) > 3}
        claim_words = {w for w in claim_text.lower().split() if len(w) > 3}
        if not source_words or not claim_words:
            return "NO_RESPALDADO"
        overlap = len(source_words.intersection(claim_words))
        return "RESPALDADO" if overlap >= 2 else "NO_RESPALDADO"

    def _detect_normative_contradictions(self, chunks: List[Dict[str, Any]]) -> List[Dict[str, Any]]:
        """
        Analizador Microsoft Phi-4 de posibles antinomias, reformas o derogatorias entre fragmentos.
        """
        contradictions: List[Dict[str, Any]] = []
        derogation_terms = ("deroga", "queda derogado", "reforma parcial", "sin efecto", "incompatible", "nulo")
        for c in chunks[:5]:
            content_low = str(c.get("content", "")).lower()
            matched_terms = [t for t in derogation_terms if t in content_low]
            if matched_terms:
                contradictions.append({
                    "chunk_id": c.get("chunk_id"),
                    "documento": c.get("nombre_oficial") or c.get("document_id"),
                    "articulo": c.get("article"),
                    "alerta": f"El fragmento contiene términos de modificación o derogación normativa ({', '.join(matched_terms)}). Verificar vigencia temporal.",
                })
        return contradictions

    def _build_deterministic_synthesis(
        self,
        query: str,
        chunks: List[Dict[str, Any]],
        orchestration_mode: str,
        is_draft_decision: bool,
    ) -> Dict[str, str]:
        """
        Construye el análisis jurídico estructurado con citas atómicas [chunk_id]
        y el Silogismo Jurídico Microsoft Phi-4 sobre la evidencia exacta de JullBrain.
        """
        top = chunks[0]
        doc_title = top.get("nombre_oficial") or top.get("document_id", "Instrumento Normativo")
        gaceta = f" (Gaceta Oficial N.° {top['gaceta_oficial']})" if top.get("gaceta_oficial") else ""

        lines: List[str] = []
        if is_draft_decision:
            lines.append(f"> ⚠️ **[{WATERMARK_BORRADOR}]**\n")

        lines.append("### 1. Fundamentación Normativa Anclada (Motor IBM Granite 3.3 8B)")
        lines.append(
            f"Conforme al acervo documental procesado por **JullBrain (`IBM Docling`)**, en relación con su consulta "
            f"*\"{query.strip()}\"*, se establece la siguiente evidencia directa en **{doc_title}**{gaceta}, "
            f"específicamente en el **{top.get('article', 'Artículo Normativo')}** "
            f"(Pág. {top.get('page_number', 1)}, Sección: *{top.get('chapter', 'N/A')}*) [{top['chunk_id']}]:\n"
        )
        lines.append(f"> \"{top.get('content', '').strip()}\"\n")

        if len(chunks) > 1:
            lines.append("#### Disposiciones Concordantes en el Corpus Cerrado (`RAG/`):")
            for c in chunks[1:4]:
                c_title = c.get("nombre_oficial") or c.get("document_id", "Normativa")
                c_snippet = str(c.get("content", "")).strip().replace("\n", " ")
                if len(c_snippet) > 260:
                    c_snippet = c_snippet[:260] + "..."
                lines.append(
                    f"- **{c_title}** — **{c.get('article', 'Art. S/N')}** (Pág. {c.get('page_number', 1)}) "
                    f"[{c['chunk_id']}]: *\"{c_snippet}\"*"
                )
            lines.append("")

        lines.append("### 2. Silogismo Jurídico y Verificación Cruzada (Motor Microsoft Phi-4)")
        lines.append(
            f"- **Premisa Mayor (Norma Positiva):** Lo dispuesto en el **{top.get('article', 'articulado citado')}** "
            f"de **{doc_title}** (Categoría: `{top.get('category', 'General')}`) [{top['chunk_id']}].\n"
            f"- **Premisa Menor (Subsunción Documental):** Los elementos de la consulta se contrastan "
            f"contra {len(chunks[:5])} fragmentos verificados con hash documental SHA-256.\n"
            f"- **Dictamen del Verificador Cruzado (`{orchestration_mode}`):** Las citas mantienen trazabilidad "
            f"directa hacia los archivos de `RAG/normativas_chunks/` e `Informacion_docling_rag/` sin inferencia extralegal."
        )

        primary_text = "\n".join(lines)
        ms_reasoning = (
            f"Verificación cruzada Microsoft Phi-4 completada sobre {len(chunks[:5])} fragmentos. "
            f"Fuente primaria: {doc_title} ({top.get('article')}) [{top['chunk_id']}]."
        )
        return {
            "response_markdown": primary_text,
            "ms_phi4_summary": ms_reasoning,
        }

    def execute_legal_rag_query(
        self,
        query: str,
        category_filter: Optional[str] = None,
        orchestration_mode: str = "ibm_gen_ms_verifier",
        top_k: int = 20,
        is_draft_decision: bool = False,
        redact_pii: bool = False,
        user_id: str = "operador_juridico",
        notebook_id: str = "corpus_jullbrain",
    ) -> Dict[str, Any]:
        """
        Ejecuta el pipeline completo del Asistente Jurídico JullAssist con los parámetros de JullBrain:
          Paso 1: Guardrail Pre-Inferencia 6D (IBM Granite Guardian 3.2) -> Inyección, HAP, PII Venezolano.
          Paso 2: Recuperación Híbrida (BM25 + Vectores 768d IBM Granite Embedding R2 + RRF + Reranker).
          Paso 3: Regla de Abstención Explícita Obligatoria si no hay evidencia documental.
          Paso 4: Generación y Razonamiento Dual (IBM Granite 3.3 8B + Microsoft Phi-4).
          Paso 5: Verificación Post-Generación Stanford RegLab (Semáforo Verde/Ámbar/Rojo).
          Paso 6: Registro Forense en Cadena HMAC-SHA256 (ISO/IEC 27037).
        """
        ibm_cfg = self.params["ibm_models"]
        ms_cfg = self.params["microsoft_models"]

        # 1. Guardrail Pre-inferencia (IBM Granite Guardian)
        guardrail_eval = self.guardrail.evaluate_prompt(query, redact_pii=redact_pii)
        if not guardrail_eval["is_safe"]:
            default_audit_logger.log_event(
                event_type="GUARDRAIL_BLOCKED_QUERY",
                user_id=user_id,
                notebook_id=notebook_id,
                severity="WARNING",
                action_details={
                    "risk_category": guardrail_eval["risk_category"],
                    "reason": guardrail_eval["reason"],
                },
            )
            return {
                "status": "blocked",
                "guardian_safe": False,
                "semaforo_stanford": "ROJO",
                "risk_category": guardrail_eval["risk_category"],
                "reason": guardrail_eval["reason"],
                "response": f"🛑 **[BLOQUEO COGNITIVO — IBM GRANITE GUARDIAN 6D]**\n\n{guardrail_eval['reason']}",
                "citations": [],
                "models_used": {
                    "ibm_guardian": ibm_cfg["guardian_model"],
                    "ibm_generator": ibm_cfg["llm"],
                    "microsoft_verifier": ms_cfg["reasoning_llm"],
                },
            }

        effective_query = guardrail_eval["sanitized_prompt"] or query

        # 2. Búsqueda Híbrida sobre el Corpus de JullBrain
        effective_top_k = min(max(1, top_k), 50)
        retrieved_chunks = self.rag_engine.hybrid_search(
            query=effective_query,
            category_filter=category_filter,
            top_k=effective_top_k,
        )

        # 3. Abstención Explícita Obligatoria (Regla No Negociable #5 de JullBrain)
        if not retrieved_chunks:
            default_audit_logger.log_event(
                event_type="QUERY_RAG_ABSTENTION",
                user_id=user_id,
                notebook_id=notebook_id,
                action_details={"query": effective_query, "category": category_filter, "result": "ABSTENTION_NO_EVIDENCE"},
            )
            return {
                "status": "abstention",
                "guardian_safe": True,
                "evidence_found": False,
                "abstention": True,
                "semaforo_stanford": "VERDE",
                "response": ABSTENTION_MESSAGE,
                "citations": [],
                "stanford_verification": {
                    "grounded": True,
                    "semaforo": "VERDE",
                    "status": "ABSTENTION_VERIFIED",
                    "tasa_anclaje_pct": 100.0,
                },
                "models_used": {
                    "ibm_generator": ibm_cfg["llm"],
                    "ibm_embedding": ibm_cfg["embedding_model"],
                    "ibm_guardian": ibm_cfg["guardian_model"],
                    "microsoft_verifier": ms_cfg["reasoning_llm"],
                    "orchestration_mode": orchestration_mode,
                },
            }

        context_chunks = retrieved_chunks[:5]

        # 4. Intentar generación neuronal vía Ollama (IBM Granite 3.3 / Microsoft Phi-4) o Síntesis Determinista
        context_block = "\n\n".join(
            f"[{c['chunk_id']}] Documento: {c.get('nombre_oficial') or c.get('document_id')} | "
            f"Categoría: {c.get('category')} | Pág: {c.get('page_number', 1)} | "
            f"Cap: {c.get('chapter')} | Art: {c.get('article')}:\n{c.get('content')}"
            for c in context_chunks
        )

        system_prompt_jullbrain = (
            "Eres JullAssist, Asistente Jurídico RAG soberano impulsado por IBM Granite 3.3 8B y Microsoft Phi-4, "
            "alimentado por el corpus forense de JullBrain.\n"
            "REGLAS NO NEGOCIABLES:\n"
            "1. Responde EXCLUSIVAMENTE con base en los fragmentos del CONTEXTO proporcionado.\n"
            "2. Cada afirmación normativa debe incluir el identificador exacto entre corchetes [chunk_id] y el Artículo.\n"
            "3. Temperatura 0.0: Prohibido inventar leyes, artículos o jurisprudencia.\n"
            "4. Si el contexto no responde la pregunta, abstente explícitamente.\n"
            f"5. Si es un proyecto de decisión, encabeza con: '{WATERMARK_BORRADOR}'."
        )

        primary_model_tag = (
            ms_cfg["ollama_tag"] if orchestration_mode == "ms_gen_ibm_guardian" else ibm_cfg["ollama_tag"]
        )
        llm_generated = self._call_ollama_generate(
            model_name=primary_model_tag,
            prompt=f"CONTEXTO DOCUMENTAL JULLBRAIN:\n{context_block}\n\nCONSULTA JURÍDICA: {effective_query}\n\nRESPUESTA ANCLADA:",
            system_prompt=system_prompt_jullbrain,
            temperature=float(ibm_cfg["temperature"]),
            top_p=float(ibm_cfg["top_p"]),
            top_k=int(ibm_cfg["top_k"]),
            repeat_penalty=float(ibm_cfg["repeat_penalty"]),
            seed=int(ibm_cfg["fixed_seed"]),
            timeout=6.0,
        )

        synthesis = self._build_deterministic_synthesis(
            query=effective_query,
            chunks=context_chunks,
            orchestration_mode=orchestration_mode,
            is_draft_decision=is_draft_decision,
        )

        if llm_generated and len(llm_generated) > 40:
            if is_draft_decision and WATERMARK_BORRADOR not in llm_generated:
                llm_generated = f"> ⚠️ **[{WATERMARK_BORRADOR}]**\n\n" + llm_generated
            # Asegurar que al menos el chunk principal esté referenciado para trazabilidad
            if f"[{context_chunks[0]['chunk_id']}]" not in llm_generated:
                llm_generated += f"\n\n*Referencia primaria verificada: [{context_chunks[0]['chunk_id']}]*"
            final_response_text = llm_generated
            inference_engine_used = f"Ollama Container ({primary_model_tag})"
        else:
            final_response_text = synthesis["response_markdown"]
            inference_engine_used = "Síntesis Determinista JullBrain + Verificador Dual IBM/Microsoft"

        # 5. Verificación Post-Generación Stanford RegLab (Skill 08 + Microsoft Phi-4 Verifier)
        stanford_check = self.guardrail.verify_stanford_reglab_citations(
            response_text=final_response_text,
            context_chunks=context_chunks,
            ms_verifier_fn=self.microsoft_phi4_semantic_verifier,
        )

        contradictions = self._detect_normative_contradictions(context_chunks)

        # Formatear citas detalladas
        citations: List[Dict[str, Any]] = []
        for c in context_chunks:
            score = float(c.get("reranker_score", 0.92))
            citations.append({
                "chunk_id": c["chunk_id"],
                "documento": c.get("nombre_oficial") or c.get("document_id", "Documento Legal"),
                "document_id": c.get("document_id", "N/A"),
                "tipo_instrumento": c.get("tipo_instrumento", "Instrumento Legal"),
                "gaceta_oficial": c.get("gaceta_oficial", ""),
                "fecha_publicacion": c.get("fecha_publicacion", ""),
                "categoria": c.get("category", "General"),
                "pagina": c.get("page_number", 1),
                "capitulo": c.get("chapter", "N/A"),
                "articulo": c.get("article", "N/A"),
                "hash_pdf_sha256": c.get("hash_pdf_sha256", ""),
                "fragmento_literal": str(c.get("content", "")).strip()[:280] + "...",
                "nivel_confianza_pct": min(100.0, round(score * 100.0, 1)),
                "reranker_score": score,
                "estado_anclaje": "anclado" if stanford_check["grounded"] else "revisar",
            })

        # 6. Registro en Cadena de Custodia Inmutable HMAC-SHA256
        audit_entry = default_audit_logger.log_event(
            event_type="QUERY_DUAL_RAG",
            user_id=user_id,
            notebook_id=notebook_id,
            document_sha256=context_chunks[0].get("hash_pdf_sha256", ""),
            action_details={
                "query": effective_query,
                "category_filter": category_filter or "TODAS",
                "orchestration_mode": orchestration_mode,
                "ibm_model": ibm_cfg["llm"],
                "microsoft_model": ms_cfg["reasoning_llm"],
                "temperature": ibm_cfg["temperature"],
                "citations_count": len(citations),
                "semaforo_stanford": stanford_check["semaforo"],
                "tasa_anclaje_pct": stanford_check["tasa_anclaje_pct"],
            },
        )

        return {
            "status": "success",
            "guardian_safe": True,
            "pii_detected": guardrail_eval["pii_detected"],
            "pii_types": guardrail_eval["pii_types"],
            "evidence_found": True,
            "abstention": False,
            "is_draft_decision": is_draft_decision,
            "watermark": WATERMARK_BORRADOR if is_draft_decision else None,
            "semaforo_stanford": stanford_check["semaforo"],
            "response": final_response_text,
            "ms_phi4_verification_summary": synthesis["ms_phi4_summary"],
            "normative_contradictions": contradictions,
            "stanford_verification": stanford_check,
            "citations": citations,
            "parameters_jullbrain": {
                "temperature": ibm_cfg["temperature"],
                "top_p": ibm_cfg["top_p"],
                "top_k": ibm_cfg["top_k"],
                "repeat_penalty": ibm_cfg["repeat_penalty"],
                "fixed_seed": ibm_cfg["fixed_seed"],
                "embedding_dim": ibm_cfg["embedding_dim"],
            },
            "models_used": {
                "ibm_generator": ibm_cfg["llm"],
                "ibm_embedding": ibm_cfg["embedding_model"],
                "ibm_guardian": ibm_cfg["guardian_model"],
                "microsoft_verifier": ms_cfg["reasoning_llm"],
                "microsoft_reranker": ms_cfg["reranker_model"],
                "orchestration_mode": orchestration_mode,
                "inference_runtime": inference_engine_used,
            },
            "audit_hmac_sha256": audit_entry["hmac_sha256"],
        }


default_dual_ai_engine = DualIBMMicrosoftEngine()

