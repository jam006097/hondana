import assert from 'node:assert/strict';
import test from 'node:test';
import { JSDOM } from 'jsdom';
import { collectHonto, hontoSpec } from './shelf.ts';
import { LoginNeeded } from '../../shared/page.ts';
import { fieldOf } from '../../shared/testing.ts';

interface Row {
  href: string;
  title: string;
  authors?: string[];
  cover?: string;
}

interface Volume {
  id: string;
  title: string;
  owned: boolean;
}

const LIST = '/my/shelf.html';
const SERIES = 'C-XYZ-1-2-3A';
const SERIES_PATH = `/my/shelf/series.html?srsid=${SERIES}&srt=0`;
const BUSY = '<p>混雑しています</p>';
const BIG = 'https://img.honto.jp/item/2/180/250';
const cover = (id: string) => `https://img.honto.jp/item/1/133/180/${id}_1.jpg`;

const counted = (total: string, last: string, html: string) =>
  `<p>検索結果 <b>${total}</b> 件中\n <b>1</b> 件～ <b>${last}</b> 件</p>${html}`;

function rowHtml({ href, title, authors = [], cover = '' }: Row, i: string) {
  const names = authors.map((n) => `<a id="dy_030_athrNm[${i}]">${n}</a>`);
  return `<a id="dy_030_prdImgFlId[${i}]"><img src="${cover}"></a>
    <a id="dy_030_prdNm[${i}]" href="${href}">${title}</a>${names.join('')}`;
}

function volumeHtml({ id, title, owned }: Volume, i: string) {
  const status = '<span class="my-shelf-status-icon">未購入</span>';
  return `<div id="myShelfModalTooltip${i}">
    <img src="https://img.honto.jp/item/2/45/60/${id}_1.jpg">
    <p class="my-shelf-series-box__title">${title}</p>
    ${owned ? '' : status}<a>レビューを書く</a></div>`;
}

const indexed = <T>(items: T[], html: (item: T, place: string) => string) =>
  items.map((item, place) => html(item, String(place)));

const listPage = (total: string, last: string, ...rows: Row[]) =>
  counted(total, last, indexed(rows, rowHtml).join(''));
const seriesPage = (total: string, last: string, ...volumes: Volume[]) =>
  counted(total, last, indexed(volumes, volumeHtml).join(''));

function hontoStore(reply: (url: URL) => string, landed?: string) {
  const asked: string[] = [];
  const fetchPage = (path: string) => {
    asked.push(path);
    const url = new URL(path, 'https://honto.jp');
    const { document } = new JSDOM(reply(url)).window;
    return Promise.resolve({ path: landed ?? url.pathname, document });
  };
  return { page: { fetchPage }, asked };
}

const isPage = (url: URL, number: string) =>
  url.searchParams.get('pgno') === number;

const single = (id: string, title: string, authors: string[] = []) => ({
  href: `https://honto.jp/ebook/pd_${id}.html`,
  title,
  authors,
  cover: cover(id),
});
const series = {
  href: `https://honto.jp/ebook/pd-series_${SERIES}.html`,
  title: '架空の漫画',
  authors: ['山田 太郎'],
  cover: cover('111'),
};

async function itemsOf(page: Parameters<typeof collectHonto>[0]) {
  const list = await collectHonto(page);
  assert.ok('items' in list);
  assert.deepEqual([list.format, list.store], ['hondana-import', 'honto']);
  return list.items;
}

test('reads single books whatever view the user has open', async () => {
  const authors = ['山田 太郎', '佐藤 花子'];
  const book = single('12345678', ' 架空の本\n ', authors);
  const { page, asked } = hontoStore(() => listPage('1', '1', book));
  assert.deepEqual(await itemsOf(page), [
    { id: '12345678', title: '架空の本', authors, coverUrl: cover('12345678') },
  ]);
  assert.deepEqual(asked, [`${LIST}?icl=2&dsptp=2&dspno=50&pgno=1`]);
});

test('stops by the count, as honto repeats page one', async () => {
  const { page, asked } = hontoStore((url) =>
    isPage(url, '2')
      ? listPage('1,002', '1,002', single('2', '二冊目'))
      : listPage('1,002', '50', single('1', '一冊目')),
  );
  const titles = fieldOf(await itemsOf(page), 'title');
  assert.deepEqual(titles, ['一冊目', '二冊目']);
  assert.equal(asked.length, 2);
});

const volume = (id: string, owned = true) => ({
  id,
  title: `架空の漫画　${id}巻`,
  owned,
});

test('opens a series into owned volumes, across its pages', async () => {
  const { page, asked } = hontoStore((url) => {
    if (url.pathname === LIST) {
      return listPage('1', '1', series);
    }
    return isPage(url, '2')
      ? seriesPage('26', '26', volume('26'))
      : seriesPage('26', '25', volume('1'), volume('2', false));
  });
  const { authors } = series;
  assert.deepEqual(await itemsOf(page), [
    { id: '1', title: '架空の漫画 1巻', authors, coverUrl: `${BIG}/1_1.jpg` },
    {
      id: '26',
      title: '架空の漫画 26巻',
      authors,
      coverUrl: `${BIG}/26_1.jpg`,
    },
  ]);
  assert.deepEqual(asked.slice(1), [
    `${SERIES_PATH}&pgno=1`,
    `${SERIES_PATH}&pgno=2`,
  ]);
});

test('a series with no owned volume is kept as one row', async () => {
  const unowned = { id: '1', title: '1巻', owned: false };
  const { page } = hontoStore((url) =>
    url.pathname === LIST
      ? listPage('1', '1', series)
      : seriesPage('1', '1', unowned),
  );
  const titles = fieldOf(await itemsOf(page), 'title');
  assert.deepEqual(titles, ['架空の漫画']);
});

test('a login that runs out inside a series is told as such', async () => {
  const { page } = hontoStore((url) =>
    url.pathname === LIST ? listPage('1', '1', series) : BUSY,
  );
  const fetchPage = async (path: string) => {
    const fetched = await page.fetchPage(path);
    return path.startsWith(LIST)
      ? fetched
      : { ...fetched, path: '/reg/login.html' };
  };
  await assert.rejects(collectHonto({ ...page, fetchPage }), LoginNeeded);
});

test('fails instead of dropping an unreadable series', async () => {
  const { page } = hontoStore((url) =>
    url.pathname === LIST ? listPage('1', '1', series) : BUSY,
  );
  await assert.rejects(collectHonto(page), /架空の漫画/);
});

test('fails instead of dropping the rest of the list', async () => {
  const { page } = hontoStore((url) =>
    isPage(url, '2') ? BUSY : listPage('2', '1', single('1', '一冊目')),
  );
  await assert.rejects(collectHonto(page), /途中/);
});

test('an unknown link is passed on without an id', async () => {
  const row = { href: 'https://honto.jp/other', title: '形の違う本' };
  const { page } = hontoStore(() => listPage('1', '1', row));
  assert.deepEqual(await itemsOf(page), [
    { id: null, title: '形の違う本', authors: [], coverUrl: null },
  ]);
});

test('being sent to the sign-in page is told to the app', async () => {
  const { page, asked } = hontoStore(() => '<form></form>', '/reg/login.html');
  assert.deepEqual(await collectHonto(page), { loginNeeded: true });
  assert.equal(asked.length, 1);
});

test('a page without a shelf gives no books', async () => {
  const { page, asked } = hontoStore(() => '<p>お知らせ</p>');
  assert.deepEqual(await itemsOf(page), []);
  assert.equal(asked.length, 1);
});

test('works only on honto, and says to sign in if empty', () => {
  const { page } = hontoStore(() => '');
  const on = (hostname: string) =>
    hontoSpec.isLibraryPage({ ...page, hostname });
  assert.equal(on('honto.jp'), true);
  assert.equal(on('evil.example'), false);
  assert.match(hontoSpec.emptyPageMessage ?? '', /ログイン/);
});

test('a list that never ends is not taken as the whole shelf', async () => {
  const { page, asked } = hontoStore(() =>
    listPage('99,999', '1', single('1', '架空の本')),
  );
  await assert.rejects(collectHonto(page), /途中までしか読めませんでした/);
  assert.equal(asked.length, 200);
});
