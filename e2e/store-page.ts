import { readFileSync } from 'node:fs';
import path from 'node:path';
import type { DOMWindow } from 'jsdom';
import { JSDOM } from 'jsdom';
import type { ProbeResult } from '../store-scripts/shared/desktop.ts';
import { neededFolder } from './fake-window.ts';

type Answer = (request: string, init?: RequestInit) => unknown;

export interface StorePageSetup {
  url: string;
  html?: string;
  answer: Answer;
}

export const SENT_TO_SIGN_IN = 'opaqueredirect';
const MAX_TURNS = 50;

export function injected(name: string): string {
  const folder = neededFolder('HONDANA_COLLECTORS');
  return readFileSync(path.join(folder, `${name}.js`), 'utf8');
}

export class FakeStorePage {
  readonly window: DOMWindow;
  readonly fetched: string[] = [];
  readonly arrived: string[] = [];

  constructor({ url, html = '', answer }: StorePageSetup) {
    const page = `<!DOCTYPE html>${html}`;
    this.window = new JSDOM(page, { url, runScripts: 'outside-only' }).window;
    const fetch = (request: string, init?: RequestInit) => {
      this.fetched.push(request);
      const body = answer(request, init);
      if (body === SENT_TO_SIGN_IN) {
        return Promise.resolve({ ok: false, status: 0, type: body });
      }
      const text = typeof body === 'string' ? body : JSON.stringify(body);
      const read = () => Promise.resolve(text);
      const place = new URL(request, url).href;
      const reply = { ok: true, status: 200, url: place };
      return Promise.resolve({ ...reply, text: read });
    };
    const arrive = (link: string) => this.arrived.push(link);
    Object.assign(this.window, { fetch, arrive });
  }

  run(name: string): void {
    const program = injected(name);
    this.window.eval(
      program.replaceAll('window.location.assign(', 'window.arrive('),
    );
  }

  look(): string {
    return this.window.eval(injected('look')) as string;
  }

  state(): unknown {
    return JSON.parse(this.window.eval(injected('state')) as string);
  }

  probe(): ProbeResult | null {
    const raw = this.window.eval(injected('probe')) as string | null;
    return raw === null ? null : (JSON.parse(raw) as ProbeResult);
  }

  async settled(): Promise<ProbeResult> {
    for (let turn = 0; turn < MAX_TURNS; turn += 1) {
      const probe = this.probe() ?? { state: 'running' };
      if (this.arrived.length > 0 || probe.state !== 'running') {
        return probe;
      }
      await new Promise((resolve) => this.window.setTimeout(resolve, 0));
    }
    throw new Error('ストアのページが終わらない');
  }
}
