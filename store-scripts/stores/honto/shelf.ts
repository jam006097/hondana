import type { Collected, StoreSpec } from '../../shared/desktop.ts';
import type { HontoBook, HontoRow } from './shelf-page.ts';
import {
  bookOf,
  hasMorePages,
  ownedVolumes,
  rowsOf,
  seriesOf,
} from './shelf-page.ts';
import type { StorePage } from '../../shared/page.ts';
import { LoginNeeded } from '../../shared/page.ts';

const HOST = 'honto.jp';
const LOGIN_PATH = '/reg/login';
const LIST_SIZE = 50;
const MAX_PAGES = 200;
const HALF_READ =
  'hontoの本棚を途中までしか読めませんでした。もう一度押してください';
const EMPTY =
  'hontoの本棚に電子書籍が見つかりませんでした。hontoにログインしているか確かめて、もう一度押してください';

type HontoPage = Pick<StorePage, 'hostname' | 'fetchPage'>;
type Fetcher = Pick<StorePage, 'fetchPage'>;

interface PagesRead {
  pages: Document[];
  end: 'complete' | 'cut-off' | 'login';
}

async function readPages(
  page: Fetcher,
  pathOf: (pageNumber: string) => string,
): Promise<PagesRead> {
  const pages: Document[] = [];
  for (let pageNumber = 1; pageNumber <= MAX_PAGES; pageNumber += 1) {
    const fetched = await page.fetchPage(pathOf(String(pageNumber)));
    if (fetched.path.startsWith(LOGIN_PATH)) {
      return { pages, end: 'login' };
    }
    const more = hasMorePages(fetched.document);
    if (more === null) {
      break;
    }
    pages.push(fetched.document);
    if (!more) {
      return { pages, end: 'complete' };
    }
  }
  return { pages, end: 'cut-off' };
}

function shelfPath(pgno: string): string {
  const view = { icl: '2', dsptp: '2', dspno: String(LIST_SIZE), pgno };
  return `/my/shelf.html?${new URLSearchParams(view).toString()}`;
}

async function readVolumes(
  page: Fetcher,
  srsid: string,
  row: HontoRow,
): Promise<HontoBook[]> {
  const { pages, end } = await readPages(page, (pgno) => {
    const params = new URLSearchParams({ srsid, srt: '0', pgno });
    return `/my/shelf/series.html?${params.toString()}`;
  });
  if (end === 'login') {
    throw new LoginNeeded();
  }
  if (end !== 'complete') {
    throw new Error(
      `「${row.title}」の巻を読めませんでした。もう一度押してください`,
    );
  }
  const owned = pages.flatMap((document) => ownedVolumes(document, row));
  return owned.length > 0 ? owned : [bookOf(row)];
}

export async function collectHonto(page: Fetcher): Promise<Collected> {
  const { pages, end } = await readPages(page, shelfPath);
  if (end === 'login') {
    return { loginNeeded: true };
  }
  if (end === 'cut-off' && pages.length > 0) {
    throw new Error(HALF_READ);
  }
  const items: HontoBook[] = [];
  for (const row of pages.flatMap(rowsOf)) {
    const series = seriesOf(row);
    const books = series ? await readVolumes(page, series, row) : [bookOf(row)];
    items.push(...books);
  }
  return { format: 'hondana-import', version: 1, store: 'honto', items };
}

export const hontoSpec: StoreSpec<HontoPage> = {
  isLibraryPage: (page) => page.hostname === HOST,
  collect: collectHonto,
  emptyPageMessage: EMPTY,
};
