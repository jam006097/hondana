import { readFileSync } from 'node:fs';

const STYLE_FILE = new URL('../crates/web/style.css', import.meta.url);
export const STYLE = readFileSync(STYLE_FILE, 'utf8');

export function declarationOf(
  selector: string,
  property: string,
): string | undefined {
  for (const rule of STYLE.split('}')) {
    const [head, body] = rule.split('{');
    if (head === undefined || body === undefined) continue;
    const selectors = head.split(',').map((part) => part.trim());
    if (!selectors.includes(selector)) continue;
    const pattern = `(?:^|;)\\s*${property}\\s*:\\s*([^;]+)`;
    const found = new RegExp(pattern).exec(body);
    if (found?.[1]) return found[1].trim();
  }
  return undefined;
}
