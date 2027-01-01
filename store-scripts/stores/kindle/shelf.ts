import type { ShelfList, StoreSpec } from '../../shared/desktop.ts';
import type { JsonRecord, StorePage } from '../../shared/page.ts';
import { asList, asRecord } from '../../shared/page.ts';

const HOST = 'read.amazon.co.jp';
const PAGE_SIZE = 50;
const MAX_PAGES = 400;
const SAMPLE = /sample/i;
const HALF_READ =
  'Kindleの本棚が長すぎて、途中までしか読めませんでした。本棚は前のままです';
const UNREADABLE = 'Kindleの返事を読めませんでした';

type KindlePage = Pick<StorePage, 'hostname' | 'fetchJson'>;

function pickItem(item: JsonRecord): object {
  return {
    asin: item['asin'],
    title: item['title'],
    authors: item['authors'],
    productUrl: item['productUrl'],
    readerUrl: item['webReaderUrl'],
    percentageRead: item['percentageRead'],
    sample: [item['resourceType'], item['originType']].some(
      (kind) => typeof kind === 'string' && SAMPLE.test(kind),
    ),
  };
}

function listPath(token: string | null): string {
  const params = new URLSearchParams({
    query: '',
    libraryType: 'BOOKS',
    sortType: 'recency',
    querySize: String(PAGE_SIZE),
  });
  if (token) {
    params.set('paginationToken', token);
  }
  return `/kindle-library/search?${params.toString()}`;
}

function nextToken(reply: JsonRecord): string | null {
  const token = reply['paginationToken'] ?? '';
  if (typeof token !== 'string') {
    throw new Error(UNREADABLE);
  }
  return token || null;
}

async function readPage(
  page: Pick<StorePage, 'fetchJson'>,
  token: string | null,
) {
  const reply = asRecord(await page.fetchJson(listPath(token)));
  if (!reply || !Array.isArray(reply['itemsList'])) {
    throw new Error(UNREADABLE);
  }
  const items = asList(reply['itemsList']).map(pickItem);
  return { items, next: nextToken(reply) };
}

export async function collectKindle(
  page: Pick<StorePage, 'fetchJson'>,
): Promise<ShelfList> {
  const items: object[] = [];
  let token: string | null = null;
  for (let count = 0; count < MAX_PAGES; count += 1) {
    const read = await readPage(page, token);
    items.push(...read.items);
    token = read.next;
    if (!token) {
      const list = { format: 'hondana-import', version: 1 } as const;
      return { ...list, store: 'kindle', order: 'recent', items };
    }
  }
  throw new Error(HALF_READ);
}

export const kindleSpec: StoreSpec<KindlePage> = {
  isLibraryPage: (page) => page.hostname === HOST,
  collect: collectKindle,
};
