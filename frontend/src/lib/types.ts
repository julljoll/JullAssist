/**
 * types.ts — Definición de Tipos para JullAssist (Astro Frontend)
 * Conectado con la API REST y el Núcleo RAG de JullBrain (https://github.com/julljoll/JullBrain.git)
 */

export type StanfordSemaforo = 'VERDE' | 'AMBAR' | 'ROJO';

export type OrchestrationMode = 
  | 'ibm_gen_ms_verifier' 
  | 'ms_gen_ibm_guardian' 
  | 'dual_consensus_ibm_ms';

export interface Citation {
  chunk_id: string;
  documento: string;
  categoria: string;
  articulo: string;
  pagina: number;
  gaceta_oficial: string;
  nivel_confianza_pct: number;
  hash_pdf_sha256?: string;
  fragmento_literal: string;
}

export interface StanfordVerification {
  grounded: boolean;
  semaforo: StanfordSemaforo;
  status: string;
  tasa_anclaje_pct: number;
  razonamiento_phi4?: string;
  verificador?: string;
}

export interface LegalQueryRequest {
  query: string;
  category_filter?: string | null;
  orchestration_mode: OrchestrationMode;
  top_k?: number;
  is_draft_decision?: boolean;
  redact_pii?: boolean;
  user_id?: string;
  notebook_id?: string;
}

export interface LegalQueryResponse {
  status: 'success' | 'abstention' | 'blocked' | 'error';
  response: string;
  semaforo_stanford: StanfordSemaforo;
  stanford_verification?: StanfordVerification;
  guardian_safe: boolean;
  evidence_found?: boolean;
  abstention?: boolean;
  citations: Citation[];
  audit_hmac_sha256?: string;
  models_used?: {
    ibm_generator?: string;
    ibm_embedding?: string;
    ibm_guardian?: string;
    microsoft_verifier?: string;
    orchestration_mode?: string;
  };
  risk_category?: string;
  reason?: string;
}

export interface JullBrainInventory {
  connected: boolean;
  rag_dir: string;
  markdown_documents_count: number;
  chunk_files_count: number;
  notebooks_count: number;
  categories: Record<string, number>;
}

export interface JullBrainStatusResponse {
  status: 'connected' | 'standby' | 'offline';
  upstream_repository: string;
  active_chunks_indexed: number;
  inventory: JullBrainInventory;
  effective_parameters: {
    ibm_models: {
      provider: string;
      llm: string;
      ollama_tag: string;
      embedding_model: string;
      guardian_model: string;
      temperature: number;
      top_p: number;
      top_k: number;
      fixed_seed: number;
    };
    microsoft_models: {
      provider: string;
      reasoning_llm: string;
      ollama_tag: string;
      reranker_model: string;
    };
    orquestacion_dual: {
      default_mode: string;
      available_modes: string[];
    };
  };
  ollama_runtime?: {
    ollama_online: boolean;
    ollama_host: string;
    installed_models: string[];
    ibm_granite_ready: boolean;
    microsoft_phi_ready: boolean;
  };
}

export interface ChatMessage {
  id: string;
  sender: 'user' | 'assistant';
  timestamp: string;
  text: string;
  status?: 'sending' | 'success' | 'blocked' | 'abstention' | 'error';
  semaforo?: StanfordSemaforo;
  citations?: Citation[];
  stanfordVerification?: StanfordVerification;
  hmacSignature?: string;
  isDraft?: boolean;
  modelsUsed?: Record<string, string>;
  rawResponse?: LegalQueryResponse;
}

export interface Notebook {
  id: string;
  name: string;
  description: string;
  user_id: string;
  sha256_hash: string;
  created_at: string;
  updated_at: string;
  documents_count?: number;
}
