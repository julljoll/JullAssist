/**
 * api.ts — Cliente API para conectar el Frontend Astro con JullAssist y el núcleo JullBrain
 */

import type {
  LegalQueryRequest,
  LegalQueryResponse,
  JullBrainStatusResponse,
  Notebook
} from './types';

// En desarrollo o producción, si PUBLIC_API_BASE no está definido, se usa la ruta relativa /api/v1 (manejada por proxy o FastAPI)
const API_BASE = (import.meta.env.PUBLIC_API_URL || '').replace(/\/$/, '');

export async function fetchJullBrainStatus(): Promise<JullBrainStatusResponse> {
  const url = `${API_BASE}/api/v1/jullbrain/status`;
  const res = await fetch(url, {
    method: 'GET',
    headers: {
      'Accept': 'application/json',
    },
  });

  if (!res.ok) {
    throw new Error(`Error ${res.status}: ${res.statusText}`);
  }

  return await res.json();
}

export async function reloadJullBrainCorpus(): Promise<{ status: string; chunks_indexed: number; rag_dir: string }> {
  const url = `${API_BASE}/api/v1/jullbrain/reload`;
  const res = await fetch(url, {
    method: 'POST',
    headers: {
      'Accept': 'application/json',
    },
  });

  if (!res.ok) {
    throw new Error(`Error recargando corpus: ${res.statusText}`);
  }

  return await res.json();
}

export async function executeLegalQuery(request: LegalQueryRequest): Promise<LegalQueryResponse> {
  const url = `${API_BASE}/api/v1/query`;
  const res = await fetch(url, {
    method: 'POST',
    headers: {
      'Content-Type': 'application/json',
      'Accept': 'application/json',
    },
    body: JSON.stringify(request),
  });

  if (!res.ok) {
    const errorText = await res.text();
    throw new Error(`Error en consulta (${res.status}): ${errorText}`);
  }

  return await res.json();
}

export async function listNotebooks(userId: string = 'operador_juridico'): Promise<Notebook[]> {
  const url = `${API_BASE}/api/v1/notebooks?user_id=${encodeURIComponent(userId)}`;
  const res = await fetch(url, {
    method: 'GET',
    headers: { 'Accept': 'application/json' },
  });

  if (!res.ok) {
    return [];
  }

  const data = await res.json();
  return data.notebooks || [];
}

export async function createNotebook(name: string, description: string = '', userId: string = 'operador_juridico'): Promise<Notebook> {
  const url = `${API_BASE}/api/v1/notebooks`;
  const res = await fetch(url, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify({ name, description, user_id: userId }),
  });

  if (!res.ok) {
    throw new Error('Error al crear expediente');
  }

  const data = await res.json();
  return data.notebook;
}

export async function getForensicAudit(limit: number = 30): Promise<any> {
  const url = `${API_BASE}/api/v1/security/audit?limit=${limit}`;
  const res = await fetch(url, {
    method: 'GET',
    headers: { 'Accept': 'application/json' },
  });

  if (!res.ok) {
    throw new Error('Error obteniendo cadena forense');
  }

  return await res.json();
}
