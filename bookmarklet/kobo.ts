import type { ShelfList, StoreSpec } from './desktop.ts';
import type { JsonRecord, StorePage } from './page.ts';
import { asList, asRecord, LoginNeeded } from './page.ts';

const HOST = 'books.rakuten.co.jp';
const LIBRARY_PATH = '/e-book/kobo/library';
const PAGE_SIZE = 100;
const MAX_PAGES = 200;
const RECENTLY_VIEWED = '2';
const BOUGHT_AND_PREVIEWS = '0';
const PREVIEW = '1';
const SIGNED_OUT = '01';
const UNREADABLE = '楽天Koboの返事を読めませんでした';

type KoboPage = Pick<StorePage, 'hostname' | 'pathname' | 'fetchJson'>;

export function listPath(pageNumber: number): string {
  const params = new URLSearchParams({
    kw: '',
    sort: RECENTLY_VIEWED,
    pn: String(pageNumber),
    pc: String(PAGE_SIZE),
    sync: '0',
    pv: BOUGHT_AND_PREVIEWS,
  });
  return `${LIBRARY_PATH}/web-api?${params.toString()}`;
}

function pickItem(item: JsonRecord): object {
  return {
    id: item['productId'],
    title: item['title'],
    authors: item['contributors'],
    coverUrl: item['imageUrl'],
    sample: String(item['previewFlg']) === PREVIEW,
  };
}

export function isSignedOut(reply: unknown): boolean {
  const result = asRecord(asRecord(reply)?.['result']);
  return result?.['resultStatus'] === SIGNED_OUT;
}

function resultOf(reply: unknown): JsonRecord {
  const result = asRecord(asRecord(reply)?.['result']);
  if (isSignedOut(reply)) {
    throw new LoginNeeded();
  }
  if (!result || !Array.isArray(result['items'])) {
    throw new Error(UNREADABLE);
  }
  return result;
}

function isLastPage(result: JsonRecord): boolean {
  const meta = asRecord(result['meta']);
  return !meta || Number(meta['endNum']) >= Number(meta['sumCount']);
}

export async function collectKobo(
  page: Pick<StorePage, 'fetchJson'>,
): Promise<ShelfList> {
  const items: object[] = [];
  for (let pageNumber = 1; pageNumber <= MAX_PAGES; pageNumber += 1) {
    const result = resultOf(await page.fetchJson(listPath(pageNumber)));
    const books = asList(result['items']);
    items.push(...books.map(pickItem));
    if (books.length === 0 || isLastPage(result)) {
      break;
    }
  }
  const list = { format: 'hondana-import', version: 1 } as const;
  return { ...list, store: 'kobo', order: 'recent', items };
}

export const koboSpec: StoreSpec<KoboPage> = {
  isLibraryPage: (page) =>
    page.hostname === HOST && page.pathname.startsWith(LIBRARY_PATH),
  collect: collectKobo,
};
