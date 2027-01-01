export type StoreCode = 'kindle' | 'kobo' | 'honto';

export function listOf(store: StoreCode, items: object[]): string {
  return JSON.stringify({ format: 'hondana-import', version: 1, store, items });
}

export function recentListOf(store: StoreCode, items: object[]): string {
  const list = { format: 'hondana-import', version: 1, store };
  return JSON.stringify({ ...list, order: 'recent', items });
}

export function kindleBook(n: number, title: string, more: object = {}) {
  return { asin: `B00000000${String(n)}`, title, authors: ['山田'], ...more };
}

export function book(id: string | number, title: string, more: object = {}) {
  return { id: String(id), title, authors: '山田', ...more };
}

export const ONE_KINDLE_BOOK = listOf('kindle', [kindleBook(1, '架空の本')]);

export const TWO_KINDLE_BOOKS = listOf('kindle', [
  kindleBook(1, 'リフォームの架空読本', {
    authors: 'Mia Ford',
    percentageRead: 30,
    productUrl: 'https://m.media-amazon.com/a.jpg',
  }),
  kindleBook(2, 'テストの架空読本', { authors: 'Kasora Name' }),
]);
