export type SignedIn = 'in' | 'out';
export type Reply =
  | { json: unknown; lasting?: true }
  | { html: string; lasting?: true }
  | { to: string };

export interface Ask {
  method: string;
  url: URL;
  body: string;
}

type Route = (ask: Ask) => Reply | null;
type Routes = Partial<Record<string, Route>>;

const KINDLE = 'read.amazon.co.jp';
const KOBO = 'books.rakuten.co.jp/e-book/kobo/library/';
const KOBO_LOGIN = 'login.account.rakuten.com/sso/authorize';
const HONTO = 'honto.jp';
const UPDATES = 'hondana-efk.pages.dev/desktop/latest.json';
const SHELF_CLASS = 'MemDisplayMyBookShelfListPc';
const SHELF_BLOCK = '11111111';

export const STORE_HOSTS = [
  KINDLE,
  'books.rakuten.co.jp',
  'login.account.rakuten.com',
  'readnow.kobo.com',
  HONTO,
  'bs.web-viewer.honto.jp',
  'hondana-efk.pages.dev',
];

export const READERS = {
  kindle: `https://${KINDLE}/?asin=B000000001`,
  kobo: 'https://readnow.kobo.com/ReadNow/12345678',
  honto: 'https://bs.web-viewer.honto.jp/dn0001/',
};
export const TITLES = ['架空の本 あ', '架空の本 い'];

const login = { html: 'ログイン' };
const shelf = { html: '本棚' };
const book = { html: '<canvas width="800" height="1200"></canvas>' };
const noUpdate = { json: { version: '0.0.1', platforms: {} } };
const always = (reply: Reply) => () => reply;

function pageOf<T>(pages: [T, T], asked: string | null): T | null {
  return { '1': pages[0], '2': pages[1] }[asked ?? '1'] ?? null;
}

const json = (value: unknown): Reply | null => (value ? { json: value } : null);

const LATER_BOOK = { asin: 'B000000003', title: '架空の本 う' };
let kindleListsRead = 0;

const kindlePages: [object, object] = [
  {
    itemsList: [
      {
        asin: 'B000000001',
        title: TITLES[0],
        webReaderUrl: READERS.kindle,
      },
    ],
    paginationToken: '2',
  },
  { itemsList: [{ asin: 'B000000002', title: TITLES[1] }] },
];

const koboPage = (productId: string, title = '', endNum = 1) => ({
  result: {
    items: [{ productId, title, previewFlg: '0' }],
    meta: { endNum, sumCount: 2 },
  },
});
const koboPages: [object, object] = [
  koboPage('12345678', TITLES[0], 1),
  koboPage('87654321', TITLES[1], 2),
];

const hontoPage = (number: string, productId: string, title = '') => ({
  html: `<p>2 件中 ${number} 件～ ${number} 件を表示</p>
    <a id="dy_030_prdNm[0]"
      href="https://honto.jp/ebook/pd_${productId}.html">${title}</a>
    <script>
      const Honto = { Common: { Ajax: { blockData: {} } } };
      Honto.Common.Ajax.blockData["a1"] =
        {"blockId":${SHELF_BLOCK},"className":"${SHELF_CLASS}"};
    </script>`,
});
const hontoPages: [Reply, Reply] = [
  hontoPage('1', '12345678', TITLES[0]),
  hontoPage('2', '87654321', TITLES[1]),
];

function asks({ searchParams }: URL, wanted: Record<string, string>): boolean {
  return Object.entries(wanted).every(([k, v]) => searchParams.get(k) === v);
}

function koboList({ url }: Ask): Reply | null {
  const wanted = { sort: '2', pc: '100', pv: '0' };
  const asked = url.searchParams.get('pn');
  return asks(url, wanted) ? lasting(json(pageOf(koboPages, asked))) : null;
}

function hontoShelf({ url }: Ask): Reply | null {
  const asked = url.searchParams.get('pgno');
  const list = { icl: '2', dsptp: '2', dspno: '50' };
  const listed = !url.search || asks(url, list);
  return listed ? lasting(pageOf(hontoPages, asked)) : null;
}

function kindleLastPage(): object {
  const [, last] = kindlePages;
  kindleListsRead += 1;
  if (kindleListsRead === 1) return last;
  return { itemsList: [...kindleItems(last), LATER_BOOK] };
}

function kindleItems(page: object): object[] {
  return 'itemsList' in page && Array.isArray(page.itemsList)
    ? (page.itemsList as object[])
    : [];
}

function kindleList({ url }: Ask): Reply | null {
  const wanted = { libraryType: 'BOOKS', sortType: 'recency', querySize: '50' };
  if (!asks(url, wanted)) return null;
  const asked = url.searchParams.get('paginationToken');
  const page = asked === '2' ? kindleLastPage() : pageOf(kindlePages, asked);
  return lasting(json(page));
}

function lasting(reply: Reply | null): Reply | null {
  return reply && !('to' in reply) ? { ...reply, lasting: true } : reply;
}

function koboReader({ body }: Ask): Reply | null {
  const right = body === JSON.stringify({ productId: '12345678' });
  const result = { resultCode: '00', url: READERS.kobo };
  return right ? { json: { result } } : null;
}

function hontoReader({ body }: Ask): Reply | null {
  const fields = Object.fromEntries(new URLSearchParams(body));
  const wanted = {
    browserViewer: '1',
    prdId: '12345678',
    blockId: SHELF_BLOCK,
    className: SHELF_CLASS,
  };
  const right = Object.entries(wanted).every(([k, v]) => fields[k] === v);
  return right ? { json: { url: READERS.honto } } : null;
}

const SWITCH = '/hondana-fake/sign-';
const AFTER_SIGN_IN: Record<string, string> = {
  [KINDLE]: READERS.kindle,
  'books.rakuten.co.jp': `https://${KOBO}`,
  [HONTO]: `https://${HONTO}/my/shelf.html`,
};

export function switchedTo({ url }: Ask): SignedIn | null {
  if (!(url.host in AFTER_SIGN_IN) || !url.pathname.startsWith(SWITCH)) {
    return null;
  }
  const asked = url.pathname.slice(SWITCH.length);
  return asked === 'in' || asked === 'out' ? asked : null;
}

function switched(ask: Ask): Reply | null {
  const to = AFTER_SIGN_IN[ask.url.host];
  const state = switchedTo(ask);
  if (!state || !to) return null;
  return state === 'in' ? { to } : { html: 'ログアウトしました' };
}

const EVERYONE: Routes = {
  [`GET ${UPDATES}`]: always(noUpdate),
  [`GET ${KINDLE}/landing`]: always(login),
  [`GET ${KOBO_LOGIN}`]: always(login),
  [`GET ${HONTO}/reg/login.html`]: always(login),
};

const MEMBERS: Routes = {
  [`GET ${KINDLE}/kindle-library`]: always(shelf),
  [`GET ${KINDLE}/kindle-library/search`]: kindleList,
  [`GET ${KINDLE}/`]: ({ url }) =>
    asks(url, { asin: 'B000000001' }) ? book : null,
  [`GET ${KOBO}`]: always(shelf),
  [`GET ${KOBO}web-api`]: koboList,
  [`POST ${KOBO}web-api/webreaderAuthLink`]: koboReader,
  'GET readnow.kobo.com/ReadNow/12345678': always(book),
  [`GET ${HONTO}/my/shelf.html`]: hontoShelf,
  [`POST ${HONTO}/view_interface.php`]: hontoReader,
  'GET bs.web-viewer.honto.jp/dn0001/': always(book),
};

const STRANGERS: Routes = {
  [`GET ${KINDLE}/`]: always({ to: '/landing' }),
  [`GET ${KINDLE}/kindle-library`]: always({ to: '/landing' }),
  [`GET ${KINDLE}/kindle-library/search`]: always({ to: '/landing' }),
  [`GET ${KOBO}`]: always({ to: `https://${KOBO_LOGIN}` }),
  [`GET ${KOBO}web-api`]: always({ json: { result: { resultStatus: '01' } } }),
  [`POST ${KOBO}web-api/webreaderAuthLink`]: always({
    json: { result: { resultStatus: '01' } },
  }),
  [`GET ${HONTO}/my/shelf.html`]: always({ to: '/reg/login.html' }),
  [`POST ${HONTO}/view_interface.php`]: always({ to: '/reg/login.html' }),
};

export function storeReply(state: SignedIn, ask: Ask): Reply | null {
  if (switchedTo(ask)) return switched(ask);
  const routes = { ...EVERYONE, ...(state === 'in' ? MEMBERS : STRANGERS) };
  const { host, pathname } = ask.url;
  return routes[`${ask.method} ${host}${pathname}`]?.(ask) ?? null;
}
