import type { ProbeResult, StoreSpec } from '../shared/desktop.ts';
import { collectForDesktop, installProbe } from '../shared/desktop.ts';
import type { Finding } from '../shared/open-book.ts';
import { goTo, openBook } from '../shared/open-book.ts';
import type { StorePage } from '../shared/page.ts';
import { browserPage } from '../shared/page.ts';

declare global {
  interface Window {
    __hondanaDesktopResult?: ProbeResult;
    __hondanaDesktopProbe?: () => string;
  }
  const HONDANA_BOOK_ID: string;
}

export function runCollector(spec: StoreSpec<StorePage>): void {
  installProbe(window);
  void collectForDesktop(window, browserPage(), spec);
}

export function runReader(find: () => Promise<Finding>): void {
  installProbe(window);
  void openBook(window, find, goTo);
}
