import type { Finding } from '../../shared/open-book.ts';
import { officialLink } from '../../shared/open-book.ts';
import type { StorePage } from '../../shared/page.ts';
import { ask, asRecord, browserPage, textOf } from '../../shared/page.ts';

const SHELF_PATH = '/my/shelf.html';
const REQUEST_PATH = '/view_interface.php';
const LOGIN_PATH = '/reg/login';
const READER_DOMAIN = '.web-viewer.honto.jp';
const NAME = /['"]?(\w+)['"]?/.source;
const SHELF_NAME = /['"]([\w.]*MemDisplayMyBookShelf\w*)['"]/.source;
const SHELF_BLOCK = new RegExp(
  [
    /blockData\[['"]?\w+['"]?\]\s*=\s*\{\s*/.source,
    `['"]?blockId['"]?\\s*:\\s*${NAME}\\s*,\\s*`,
    `['"]?className['"]?\\s*:\\s*${SHELF_NAME}`,
  ].join(''),
);
const FORM = 'application/x-www-form-urlencoded; charset=UTF-8';
const NOT_READABLE =
  'この本はブラウザでは開けませんでした。hontoの「ブラウザで読む」に対応していない本は、hontoのアプリで読んでください';

export interface HontoReaderPage extends Pick<
  StorePage,
  'document' | 'fetchPage'
> {
  postForm: (path: string, fields: Record<string, string>) => Promise<string>;
}

interface ShelfBlock {
  blockId: string;
  className: string;
}

function shelfBlock(document: Document): ShelfBlock | null {
  const scripts = [...document.querySelectorAll('script:not([src])')];
  const code = scripts.map((script) => script.textContent).join('\n');
  const [, blockId, className] = SHELF_BLOCK.exec(code) ?? [];
  return blockId && className ? { blockId, className } : null;
}

function linkIn(reply: string): string | null {
  try {
    return officialLink(asRecord(JSON.parse(reply))?.['url'], READER_DOMAIN);
  } catch {
    return null;
  }
}

async function askReader(
  page: HontoReaderPage,
  document: Document,
  prdId: string,
): Promise<string | null> {
  const block = shelfBlock(document);
  if (!block) {
    return null;
  }
  const wish = { browserViewer: '1', prdId, isPart: 'true' };
  const fields = { ...wish, noResponse: 'false', ...block };
  return linkIn(await page.postForm(REQUEST_PATH, fields));
}

export async function findHontoReader(
  page: HontoReaderPage,
  productId: string,
): Promise<Finding> {
  const atOnce = await askReader(page, page.document, productId);
  if (atOnce) {
    return { link: atOnce };
  }
  const shelf = await page.fetchPage(SHELF_PATH);
  if (shelf.path.startsWith(LOGIN_PATH)) {
    return { login: true };
  }
  const link = await askReader(page, shelf.document, productId);
  return link ? { link } : { reason: NOT_READABLE };
}

export function hontoReaderPage(): HontoReaderPage {
  return {
    ...browserPage(),
    postForm: async (path, fields) => {
      const response = await ask(path, {
        method: 'POST',
        headers: { 'Content-Type': FORM },
        body: new URLSearchParams(fields).toString(),
      });
      return textOf(response);
    },
  };
}
