import assert from 'node:assert/strict';
import type { StoreCode } from './books.ts';
import type { FakeWindow, Replies } from './fake-window.ts';
import { fakeWindow, startApp } from './fake-window.ts';

export const LIBRARY_KEY = 'hondana.library.v1';
export const PERSIST_KEY = 'hondana.persist';
export const VIEW_KEY = 'hondana.view.v1';
export const HAND_KEY = 'hondana.grouping.v1';
const PREPARE_AFTER_MS = 3000;
const TURNS_TO_SETTLE = 8;
const MOST_TURNS = 500;
const COVERS = '.shelf .book a.open-cover';

type Field = HTMLInputElement | HTMLSelectElement;

interface AppOptions {
  replies?: Replies;
  storage?: Record<string, string>;
}

export function refusing(message: string) {
  return () => Promise.reject(message);
}

function shownText(element: Element): string {
  return element.textContent.trim();
}

export class App {
  readonly fake: FakeWindow;

  constructor(fake: FakeWindow) {
    this.fake = fake;
  }

  get document(): Document {
    return this.fake.window.document;
  }

  all(selector: string): HTMLElement[] {
    return [...this.document.querySelectorAll<HTMLElement>(selector)];
  }

  one(selector: string): HTMLElement {
    const found = this.document.querySelector<HTMLElement>(selector);
    assert.ok(found, `画面にない: ${selector}`);
    return found;
  }

  text(selector: string): string {
    return shownText(this.one(selector));
  }

  texts(selector: string): string[] {
    return this.all(selector).map(shownText);
  }

  attributes(selector: string, name: string): (string | null)[] {
    return this.all(selector).map((element) => element.getAttribute(name));
  }

  attribute(selector: string, name: string): string | null {
    return this.one(selector).getAttribute(name);
  }

  is(selector: string, state: string): boolean {
    return this.one(selector).matches(state);
  }

  value(selector: string): string {
    return (this.one(selector) as Field).value;
  }

  titles(): string[] {
    return this.all('.book .title')
      .filter((title) => !title.closest('[hidden], .recent-row'))
      .map(shownText);
  }

  saved(key = LIBRARY_KEY): string | null {
    return this.fake.window.localStorage.getItem(key);
  }

  device(): Record<string, string> {
    const kept = this.fake.window.localStorage;
    const keys = Array.from({ length: kept.length }, (_, at) => kept.key(at));
    return Object.fromEntries(
      keys.flatMap((key) => (key === null ? [] : [[key, kept.getItem(key)]])),
    ) as Record<string, string>;
  }

  async settle(): Promise<void> {
    for (let turn = 0; turn < TURNS_TO_SETTLE; turn += 1) {
      await new Promise((resolve) => setImmediate(resolve));
      this.fake.clock.advance(0);
    }
  }

  async until(done: () => boolean): Promise<void> {
    for (let turn = 0; turn < MOST_TURNS && !done(); turn += 1) {
      await new Promise((resolve) => setTimeout(resolve, 1));
      await this.settle();
    }
    assert.ok(done(), '待っても画面が変わらない');
  }

  nothingShown(selector: string): void {
    assert.equal(this.all(selector).length, 0, `画面にある: ${selector}`);
  }

  everyIs(selector: string, state: string): boolean {
    this.one(selector);
    return this.all(selector).every((element) => element.matches(state));
  }

  async hear(event: string, payload: string | null = null): Promise<void> {
    const listener = this.fake.heard.get(event);
    assert.ok(listener, `聞いていない知らせ: ${event}`);
    listener({ payload });
    await this.settle();
  }

  async pass(ms: number): Promise<void> {
    this.fake.clock.advance(ms);
    await this.settle();
  }

  async click(selector: string): Promise<void> {
    this.one(selector).click();
    await this.settle();
  }

  async input(selector: string, value: string): Promise<void> {
    await this.enter(selector, { value }, 'input');
  }

  async choose(selector: string, value: string): Promise<void> {
    await this.enter(selector, { value }, 'change');
  }

  async check(selector: string, checked: boolean): Promise<void> {
    await this.enter(selector, { checked }, 'change');
  }

  async read(store: StoreCode): Promise<void> {
    await this.click(`button.store-collect[data-store="${store}"]`);
  }

  async collect(store: StoreCode, list: string): Promise<void> {
    this.fake.replies['collect_from_store'] = list;
    await this.read(store);
    this.fake.calls.length = 0;
  }

  async openTitled(title: string): Promise<void> {
    const cover = this.all(COVERS)[this.titles().indexOf(title)];
    assert.ok(cover, `本が無い: ${title}`);
    cover.click();
    await this.settle();
  }

  async refreshList(): Promise<void> {
    await this.click('button.refresh-list');
    await this.settle();
  }

  prepareReaders(): Promise<void> {
    return this.pass(PREPARE_AFTER_MS);
  }

  callsOf(command: string) {
    return this.fake.calls.filter((call) => call.command === command);
  }

  private async enter(
    selector: string,
    entry: { value: string } | { checked: boolean },
    event: string,
  ): Promise<void> {
    const field = Object.assign(this.one(selector), entry);
    field.dispatchEvent(new this.fake.window.Event(event, { bubbles: true }));
    await this.settle();
  }
}

export async function openApp(options: AppOptions = {}): Promise<App> {
  const fake = fakeWindow(options.replies ?? {}, options.storage ?? {});
  await startApp(fake.window);
  const app = new App(fake);
  await app.settle();
  return app;
}

export async function reopened(app: App, replies: Replies = {}): Promise<App> {
  return openApp({ replies, storage: app.device() });
}
