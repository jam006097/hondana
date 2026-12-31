import type { ProbeResult, ProbeSlot } from './desktop.ts';
import { errorText, LoginNeeded } from './page.ts';

export type Finding = { link: string } | { login: true } | { reason: string };

function resultOf(finding: Exclude<Finding, { link: string }>): ProbeResult {
  return 'login' in finding
    ? { state: 'login' }
    : { state: 'failed', message: finding.reason };
}

function failureOf(error: unknown): ProbeResult {
  if (error instanceof LoginNeeded) {
    return { state: 'login' };
  }
  const message = `本を開けませんでした: ${errorText(error)}`;
  return { state: 'failed', message };
}

export async function openBook(
  slot: ProbeSlot,
  find: () => Promise<Finding>,
  go: (link: string) => void,
): Promise<void> {
  slot.__hondanaDesktopResult = { state: 'running' };
  try {
    const finding = await find();
    if ('link' in finding) {
      go(finding.link);
    } else {
      slot.__hondanaDesktopResult = resultOf(finding);
    }
  } catch (error) {
    slot.__hondanaDesktopResult = failureOf(error);
  }
}

function placeOf(link: string): URL | null {
  try {
    return new URL(link);
  } catch {
    return null;
  }
}

export function officialLink(link: unknown, domain: string): string | null {
  const place = typeof link === 'string' ? placeOf(link) : null;
  const official =
    place?.protocol === 'https:' && place.hostname.endsWith(domain);
  return official ? String(link) : null;
}

export function goTo(link: string): void {
  window.location.assign(link);
}
