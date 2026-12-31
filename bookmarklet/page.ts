export interface FetchedPage {
  path: string;
  document: Document;
}

export interface StorePage {
  hostname: string;
  pathname: string;
  document: Document;
  fetchJson: (path: string) => Promise<unknown>;
  fetchPage: (path: string) => Promise<FetchedPage>;
}

export type JsonRecord = Partial<Record<string, unknown>>;

export function asRecord(value: unknown): JsonRecord | null {
  return typeof value === 'object' && value !== null ? value : null;
}

export function asList(value: unknown): JsonRecord[] {
  const items: unknown[] = Array.isArray(value) ? value : [];
  return items.map((item) => asRecord(item) ?? {});
}

export function errorText(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

async function fetchOk(path: string): Promise<Response> {
  const response = await window.fetch(path);
  if (!response.ok) {
    throw new Error(`HTTP ${String(response.status)}`);
  }
  return response;
}

async function fetchJson(path: string): Promise<unknown> {
  const response = await fetchOk(path);
  return response.json();
}

async function fetchPage(path: string): Promise<FetchedPage> {
  const response = await fetchOk(path);
  const html = await response.text();
  return {
    path: new URL(response.url, window.location.href).pathname,
    document: new window.DOMParser().parseFromString(html, 'text/html'),
  };
}

export function browserPage(): StorePage {
  return {
    hostname: window.location.hostname,
    pathname: window.location.pathname,
    document: window.document,
    fetchJson,
    fetchPage,
  };
}
