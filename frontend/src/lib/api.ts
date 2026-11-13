/**
 * api.ts — Cliente API para conectar el Frontend Astro / Desktop con JullBrain Cloud
 * Soporta configuración dinámica de servidor en la nube (REST API y MCP)
 */

import type {
  LegalQueryRequest,
  LegalQueryResponse,
  JullBrainStatusResponse,
  Notebook
} from './types';

export function getApiBase(): string {
  if (typeof window !== 'undefined') {
    const saved = localStorage.getItem('jullbrain_cloud_url');
    if (saved && saved.trim()) {
      return saved.trim().replace(/\/$/, '');
    }
  }
  return (import.meta.env.PUBLIC_API_URL || '').replace(/\/$/, '');
}

export function setApiBase(url: string): void {
  if (typeof window !== 'undefined') {
    localStorage.setItem('jullbrain_cloud_url', url.trim());
  }
}

export function getAuthToken(): string {
  if (typeof window !== 'undefined') {
    return localStorage.getItem('jullbrain_cloud_token') || '';
  }
  return '';
}

export function setAuthToken(token: string): void {
  if (typeof window !== 'undefined') {
    localStorage.setItem('jullbrain_cloud_token', token.trim());
  }
}

function getHeaders(contentType: boolean = false): Record<string, string> {
  const headers: Record<string, string> = {
    'Accept': 'application/json',
  };
  if (contentType) {
    headers['Content-Type'] = 'application/json';
  }
  const token = getAuthToken();
  if (token) {
    headers['Authorization'] = `Bearer ${token}`;
  }
  return headers;
}

export async function fetchJullBrainStatus(): Promise<JullBrainStatusResponse> {
  const url = `${getApiBase()}/api/v1/jullbrain/status`;
  const res = await fetch(url, {
    method: 'GET',
    headers: getHeaders(),
  });

  if (!res.ok) {
    throw new Error(`Error ${res.status}: ${res.statusText}`);
  }

  return await res.json();
}

export async function reloadJullBrainCorpus(): Promise<{ status: string; chunks_indexed: number; rag_dir: string }> {
  const url = `${getApiBase()}/api/v1/jullbrain/reload`;
  const res = await fetch(url, {
    method: 'POST',
    headers: getHeaders(),
  });

  if (!res.ok) {
    throw new Error(`Error recargando corpus: ${res.statusText}`);
  }

  return await res.json();
}

export async function executeLegalQuery(request: LegalQueryRequest): Promise<LegalQueryResponse> {
  const url = `${getApiBase()}/api/v1/query`;
  const res = await fetch(url, {
    method: 'POST',
    headers: getHeaders(true),
    body: JSON.stringify(request),
  });

  if (!res.ok) {
    const errorText = await res.text();
    throw new Error(`Error en consulta (${res.status}): ${errorText}`);
  }

  return await res.json();
}

export async function listNotebooks(userId: string = 'operador_juridico'): Promise<Notebook[]> {
  const url = `${getApiBase()}/api/v1/notebooks?user_id=${encodeURIComponent(userId)}`;
  const res = await fetch(url, {
    method: 'GET',
    headers: getHeaders(),
  });

  if (!res.ok) {
    return [];
  }

  const data = await res.json();
  return data.notebooks || [];
}

export async function createNotebook(name: string, description: string = '', userId: string = 'operador_juridico'): Promise<Notebook> {
  const url = `${getApiBase()}/api/v1/notebooks`;
  const res = await fetch(url, {
    method: 'POST',
    headers: getHeaders(true),
    body: JSON.stringify({ name, description, user_id: userId }),
  });

  if (!res.ok) {
    throw new Error('Error al crear expediente');
  }

  const data = await res.json();
  return data.notebook;
}

export async function getForensicAudit(limit: number = 30): Promise<any> {
  const url = `${getApiBase()}/api/v1/security/audit?limit=${limit}`;
  const res = await fetch(url, {
    method: 'GET',
    headers: getHeaders(),
  });

  if (!res.ok) {
    throw new Error('Error obteniendo cadena forense');
  }

  return await res.json();
}
