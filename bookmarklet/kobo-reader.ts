import type { Finding } from './open-book.ts';
import { officialLink } from './open-book.ts';
import { asRecord } from './page.ts';

const LINK_PATH = '/e-book/kobo/library/web-api/webreaderAuthLink';
const READER_DOMAIN = '.kobo.com';
const REPLY_OK = '00';
const NOT_READABLE =
  'この本はブラウザでは開けませんでした。小説などの文字の本は、楽天Koboのアプリで読んでください。漫画や雑誌なのに開かない時は「楽天Koboにログイン」でログインし直してください';

export interface KoboReaderPage {
  postJson: (path: string, body: object) => Promise<unknown>;
}

export async function findKoboReader(
  page: KoboReaderPage,
  productId: string,
): Promise<Finding> {
  const reply = asRecord(await page.postJson(LINK_PATH, { productId }));
  const result = asRecord(reply?.['result']);
  const link =
    result?.['resultCode'] === REPLY_OK
      ? officialLink(result['url'], READER_DOMAIN)
      : null;
  return link ? { link } : { reason: NOT_READABLE };
}

export function koboReaderPage(): KoboReaderPage {
  return {
    postJson: async (path, body) => {
      const response = await window.fetch(path, {
        method: 'POST',
        headers: { 'Content-Type': 'application/json; charset=utf-8' },
        body: JSON.stringify(body),
      });
      return (await response.json()) as unknown;
    },
  };
}
