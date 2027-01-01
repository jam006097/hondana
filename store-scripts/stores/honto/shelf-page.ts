export interface HontoRow {
  href: string;
  title: string;
  authors: string[];
  coverUrl: string | null;
}

export interface HontoBook {
  id: string | null;
  title: string;
  authors: string[];
  coverUrl: string | null;
}

const PRODUCT = /\/pd_(\d+)\.html/;
const SERIES = /\/pd-series_([\w-]+)\.html/;
const COVER_ID = /\/(\d+)_\d+\.\w+$/;
const COUNT = /([\d,]+)\s*件中\s*[\d,]+\s*件\s*[～〜~-]\s*([\d,]+)\s*件/;
const NOT_OWNED = '未購入';

function textOf(element: Element | null): string {
  return element ? element.textContent.replace(/\s+/g, ' ').trim() : '';
}

function imageOf(area: Element | null): string | null {
  const image = area?.querySelector('img[src^="https://"]');
  return image?.getAttribute('src') ?? null;
}

function numberOf(text: string | undefined): number {
  return Number((text ?? '').replaceAll(',', ''));
}

export function hasMorePages(document: Document): boolean | null {
  const found = COUNT.exec(textOf(document.body));
  return found ? numberOf(found[2]) < numberOf(found[1]) : null;
}

export function rowsOf(document: Document): HontoRow[] {
  const titles = [...document.querySelectorAll('[id^="dy_030_prdNm["]')];
  return titles.map((title) => {
    const place = title.id.slice(title.id.indexOf('['));
    const authors = document.querySelectorAll(`[id="dy_030_athrNm${place}"]`);
    return {
      href: title.getAttribute('href') ?? '',
      title: textOf(title),
      authors: [...authors].map(textOf),
      coverUrl: imageOf(document.getElementById(`dy_030_prdImgFlId${place}`)),
    };
  });
}

export function seriesOf(row: HontoRow): string | null {
  return SERIES.exec(row.href)?.[1] ?? null;
}

export function bookOf({ href, ...shown }: HontoRow): HontoBook {
  return { id: PRODUCT.exec(href)?.[1] ?? null, ...shown };
}

function isOwned(tile: Element): boolean {
  return textOf(tile.querySelector('.my-shelf-status-icon')) !== NOT_OWNED;
}

function volumeOf(tile: Element, authors: string[]): HontoBook {
  const cover = imageOf(tile);
  return {
    id: COVER_ID.exec(cover ?? '')?.[1] ?? null,
    title: textOf(tile.querySelector('.my-shelf-series-box__title')),
    authors,
    coverUrl: cover?.replace('/45/60/', '/180/250/') ?? null,
  };
}

export function ownedVolumes(document: Document, row: HontoRow): HontoBook[] {
  const tiles = document.querySelectorAll('[id^="myShelfModalTooltip"]');
  return [...tiles].filter(isOwned).map((tile) => volumeOf(tile, row.authors));
}
