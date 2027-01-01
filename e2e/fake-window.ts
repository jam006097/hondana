import { readFileSync } from 'node:fs';
import path from 'node:path';
import type { DOMWindow } from 'jsdom';
import { JSDOM } from 'jsdom';
import { FakeClock } from './fake-clock.ts';

export type Args = Record<'store' | 'id' | 'url', string>;
export type Handler = (args: Args) => unknown;
export type Replies = Partial<Record<string, string | Handler>>;
type WasmInit = (from: { module_or_path: ArrayBuffer }) => Promise<unknown>;

type Listener = (event: { payload: string | null }) => void;

export interface Call {
  command: string;
  args?: Args;
}

export interface FakeWindow {
  window: DOMWindow;
  clock: FakeClock;
  scrolls: (string | number)[];
  commands: string[];
  calls: Call[];
  replies: Replies;
  heard: Map<string, Listener>;
}

const APP_URL = 'https://hondana.example/';
const PAGE = '<!DOCTYPE html><html lang="ja"><head></head><body></body></html>';
export const RUNNING_VERSION = '0.2.1';
const ASK_VERSION = 'plugin:app|version';
const DECLARED = readFileSync('crates/desktop/build.rs', 'utf8');
const COMMANDS = [...DECLARED.matchAll(/^ {4}"(\w+)",$/gm)].map(([, n]) => n);

export function neededFolder(name: string): string {
  const folder = process.env[name];
  if (!folder) {
    throw new Error(
      `${name} がありません。scripts/e2e.sh から動かしてください`,
    );
  }
  return folder;
}

function recordScrolls(window: DOMWindow, scrolls: (string | number)[]): void {
  Object.defineProperty(window, 'scrollY', { value: 0, writable: true });
  Object.assign(window, {
    scrollTo: (_x: number, y: number) => scrolls.push(y),
  });
  window.Element.prototype.scrollIntoView = function scrollIntoView() {
    scrolls.push(`.${[...this.classList].at(-1) ?? ''}`);
  };
}

function invokeOn({ commands, calls, replies }: FakeWindow) {
  return async (command: string, args?: Args): Promise<unknown> => {
    if (command === ASK_VERSION) {
      return RUNNING_VERSION;
    }
    if (!COMMANDS.includes(command)) {
      throw new Error(`アプリに無い命令です: ${command}`);
    }
    commands.push(command);
    const given = { ...args } as Args;
    if (command !== 'check_for_update') {
      calls.push(args ? { command, args: given } : { command });
    }
    const reply = replies[command];
    return (typeof reply === 'function' ? await reply(given) : reply) ?? null;
  };
}

function tauriOf(fake: FakeWindow) {
  const listen = (name: string, listener: Listener) => {
    fake.heard.set(name, listener);
    return Promise.resolve();
  };
  return { core: { invoke: invokeOn(fake) }, event: { listen } };
}

export function fakeWindow(
  replies: Replies,
  storage: Record<string, string>,
): FakeWindow {
  const { window } = new JSDOM(PAGE, {
    url: APP_URL,
    runScripts: 'outside-only',
    pretendToBeVisual: true,
  });
  const clock = new FakeClock();
  const records = { clock, scrolls: [], commands: [], calls: [] };
  const heard = new Map<string, Listener>();
  const fake: FakeWindow = { window, replies, heard, ...records };
  clock.installOn(window);
  recordScrolls(window, fake.scrolls);
  Object.assign(window, { __TAURI__: tauriOf(fake) });
  for (const [key, value] of Object.entries(storage)) {
    window.localStorage.setItem(key, value);
  }
  return fake;
}

export async function startApp(window: DOMWindow): Promise<void> {
  const bundle = neededFolder('HONDANA_BUNDLE');
  const glue = readFileSync(path.join(bundle, 'hondana-web.js'), 'utf8');
  const wasm = readFileSync(path.join(bundle, 'hondana-web_bg.wasm'));
  const init = window.eval(`${glue}\nwasm_bindgen;`) as WasmInit;
  const bytes = new window.Uint8Array(wasm.length);
  bytes.set(wasm);
  const from = new window.Object() as { module_or_path: ArrayBuffer };
  from.module_or_path = bytes.buffer;
  await init(from);
}
