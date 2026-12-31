import { errorText, LoginNeeded } from './page.ts';

export type ProbeResult =
  | { state: 'running' }
  | { state: 'login' }
  | { state: 'done'; payload: string }
  | { state: 'failed'; message: string };

export interface ProbeSlot {
  __hondanaDesktopResult?: ProbeResult;
  __hondanaDesktopProbe?: () => string;
}

export interface ShelfList {
  format: 'hondana-import';
  version: 1;
  store: string;
  order?: 'recent';
  items: object[];
}

export type Collected = ShelfList | { loginNeeded: true };

export interface StoreSpec<Page> {
  isLibraryPage: (page: Page) => boolean;
  collect: (page: Page) => Promise<Collected>;
  emptyPageMessage?: string;
}

const WRONG_PAGE =
  'ログインしたあと、本棚のページを開いてから読み込んでください';

function resultOf(collected: Collected, emptyMessage?: string): ProbeResult {
  if ('loginNeeded' in collected) {
    return { state: 'login' };
  }
  if (collected.items.length === 0 && emptyMessage) {
    return { state: 'failed', message: emptyMessage };
  }
  return { state: 'done', payload: JSON.stringify(collected) };
}

async function collect<Page>(
  page: Page,
  spec: StoreSpec<Page>,
): Promise<ProbeResult> {
  if (!spec.isLibraryPage(page)) {
    return { state: 'failed', message: WRONG_PAGE };
  }
  try {
    return resultOf(await spec.collect(page), spec.emptyPageMessage);
  } catch (error) {
    if (error instanceof LoginNeeded) {
      return { state: 'login' };
    }
    const reason = errorText(error);
    return { state: 'failed', message: `取り込めませんでした: ${reason}` };
  }
}

export async function collectForDesktop<Page>(
  slot: ProbeSlot,
  page: Page,
  spec: StoreSpec<Page>,
): Promise<void> {
  slot.__hondanaDesktopResult = { state: 'running' };
  slot.__hondanaDesktopResult = await collect(page, spec);
}

export function desktopProbe(slot: ProbeSlot): string {
  return JSON.stringify(slot.__hondanaDesktopResult ?? null);
}

export function installProbe(slot: ProbeSlot): void {
  slot.__hondanaDesktopProbe = () => desktopProbe(slot);
}
