import { existsSync, readFileSync } from 'node:fs';
import type { ServerResponse } from 'node:http';
import { createServer } from 'node:http';

interface Manifest {
  platforms: Record<string, { url: string; signature: string }>;
}

const [releases = '', port = '', manner = '', tampered = ''] =
  process.argv.slice(2);
const PUBLIC_SITE = 'https://hondana-efk.pages.dev';
const HERE = `http://127.0.0.1:${port}`;
const PUBLISHED = '/desktop/';
const MANIFEST = `${PUBLISHED}latest.json`;

function manifest(): string {
  const file = readFileSync(`${releases}/latest.json`, 'utf8');
  const read = JSON.parse(file) as Manifest;
  for (const platform of Object.values(read.platforms)) {
    platform.url = platform.url.replace(PUBLIC_SITE, HERE);
  }
  return JSON.stringify(read);
}

function sendArchive(response: ServerResponse, file: string): void {
  const archive = readFileSync(manner === 'tampered' ? tampered : file);
  response.setHeader('Content-Length', archive.length);
  if (manner === 'stalled') {
    response.write(archive.subarray(0, 1000));
  } else {
    response.end(archive);
  }
}

createServer((request, response) => {
  const asked = request.url ?? '';
  const file = `${releases}/${asked.slice(PUBLISHED.length)}`;
  if (asked === MANIFEST) {
    response.setHeader('Content-Type', 'application/json');
    response.end(manifest());
  } else if (asked.startsWith(PUBLISHED) && existsSync(file)) {
    sendArchive(response, file);
  } else {
    response.writeHead(404).end();
  }
}).listen(Number(port), '127.0.0.1');
