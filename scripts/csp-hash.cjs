const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');

const dist = process.argv[2];
const html = fs.readFileSync(path.join(dist, 'index.html'), 'utf8');
const inline = [...html.matchAll(/<script(?![^>]*\bsrc=)[^>]*>([\s\S]*?)<\/script>/g)].map((m) => m[1]);
const hashes = inline.map((body) => `'sha256-${crypto.createHash('sha256').update(body).digest('base64')}'`);
const headersPath = path.join(dist, '_headers');
const headers = fs.readFileSync(headersPath, 'utf8');
const marker = "script-src 'self' 'wasm-unsafe-eval'";
if (!headers.includes(marker)) {
  throw new Error('_headers の script-src が想定と違います');
}
fs.writeFileSync(headersPath, headers.replace(marker, [marker, ...hashes].join(' ')));
console.log(`インラインスクリプト ${hashes.length} 件のハッシュを CSP に入れました`);
