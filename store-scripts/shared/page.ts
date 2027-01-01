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

export class LoginNeeded extends Error {}

const SENT_AWAY = 'opaqueredirect';
const OUT_OF_REACH =
  'ストアにつながりませんでした。ネットにつながっているか確かめて、もう一度押してください';

async function reached<T>(work: () => Promise<T>): Promise<T> {
  try {
    return await work();
  } catch {
    throw new Error(OUT_OF_REACH);
  }
}

export function ask(path: string, init?: RequestInit): Promise<Response> {
  return reached(() => window.fetch(path, { ...init, cache: 'no-store' }));
}

export function textOf(response: Response): Promise<string> {
  return reached(() => response.text());
}

export async function jsonOf(response: Response): Promise<unknown> {
  const text = await textOf(response);
  try {
    return JSON.parse(text) as unknown;
  } catch {
    return null;
  }
}

export async function askWithoutLeaving(
  path: string,
  init?: RequestInit,
): Promise<Response> {
  const response = await ask(path, { ...init, redirect: 'manual' });
  if (response.type === SENT_AWAY) {
    throw new LoginNeeded();
  }
  return response;
}

function ensureOk(response: Response): Response {
  if (!response.ok) {
    throw new Error(`HTTP ${String(response.status)}`);
  }
  return response;
}

async function fetchJson(path: string): Promise<unknown> {
  return jsonOf(ensureOk(await askWithoutLeaving(path)));
}

async function fetchPage(path: string): Promise<FetchedPage> {
  const response = ensureOk(await ask(path));
  const html = await textOf(response);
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
