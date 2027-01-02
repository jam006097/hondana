import { readFileSync } from 'node:fs';
import type { IncomingMessage, ServerResponse } from 'node:http';
import { createServer as createProxy } from 'node:http';
import { createServer } from 'node:https';
import type { AddressInfo } from 'node:net';
import path from 'node:path';
import { text } from 'node:stream/consumers';
import type { Reply, SignedIn } from './store-replies.ts';
import { STORE_HOSTS, storeReply, switchedTo } from './store-replies.ts';

const [, , folder = '', startedAs = ''] = process.argv;
let state = startedAs as SignedIn;

const KEEP_FOR_AN_HOUR = 'private, max-age=3600';

function send(response: ServerResponse, reply: Reply): void {
  if ('lasting' in reply) {
    response.setHeader('cache-control', KEEP_FOR_AN_HOUR);
  }
  if ('to' in reply) {
    response.writeHead(302, { location: reply.to }).end();
  } else if ('json' in reply) {
    response.setHeader('content-type', 'application/json');
    response.end(JSON.stringify(reply.json));
  } else {
    response.setHeader('content-type', 'text/html; charset=utf-8');
    response.end(`<!DOCTYPE html><title>架空</title>${reply.html}`);
  }
}

async function answer(
  request: IncomingMessage,
  response: ServerResponse,
): Promise<void> {
  const { method = '', headers, url: place = '/' } = request;
  const url = new URL(place, `https://${headers.host ?? ''}`);
  const ask = { method, url, body: await text(request) };
  state = switchedTo(ask) ?? state;
  const reply = storeReply(state, ask);
  const known = reply ? 'known' : 'unknown';
  console.log(`${known} ${method} ${url.host}${url.pathname}`);
  if (reply) {
    send(response, reply);
  } else {
    response.writeHead(404).end();
  }
}

if (folder === '--hosts') {
  console.log(STORE_HOSTS.map((host) => `DNS:${host}`).join(','));
  process.exit(0);
}

const secret = (name: string) => readFileSync(path.join(folder, name));
const stores = createServer(
  { key: secret('key.pem'), cert: secret('cert.pem') },
  (request, response) => void answer(request, response),
);
const proxy = createProxy((request, response) => {
  console.log(`unknown ${request.url ?? ''}`);
  response.writeHead(403).end();
});

proxy.on('connect', (request, socket) => {
  const place = request.url ?? '';
  if (STORE_HOSTS.some((host) => place === `${host}:443`)) {
    socket.write('HTTP/1.1 200 OK\r\n\r\n');
    stores.emit('connection', socket);
  } else {
    const nobody = place.startsWith('127.0.0.1:');
    console.log(`${nobody ? 'nobody' : 'unknown'} ${place}`);
    socket.end('HTTP/1.1 502 Unreachable\r\n\r\n');
  }
});

proxy.listen(0, '127.0.0.1', () => {
  console.log(`port ${String((proxy.address() as AddressInfo).port)}`);
});
