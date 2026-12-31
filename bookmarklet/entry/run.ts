import type { ProbeResult, StoreSpec } from '../desktop.ts';
import { collectForDesktop, installProbe } from '../desktop.ts';
import type { Finding } from '../open-book.ts';
import { goTo, openBook } from '../open-book.ts';
import type { StorePage } from '../page.ts';
import { browserPage } from '../page.ts';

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
