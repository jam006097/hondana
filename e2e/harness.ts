import assert from 'node:assert/strict';
import type { StoreCode } from './books.ts';
import type { FakeWindow, Replies } from './fake-window.ts';
import { fakeWindow, startApp } from './fake-window.ts';

export const LIBRARY_KEY = 'hondana.library.v1';
export const PERSIST_KEY = 'hondana.persist';
const PREPARE_AFTER_MS = 3000;
const COVERS = '.shelf .book a.open-cover';

type Field = HTMLInputElement | HTMLSelectElement;

interface AppOptions {
  replies?: Replies;
  storage?: Record<string, string>;
}

export function refusing(message: string) {
  return () => Promise.reject(message);
}

function shownText(element: Element | null): string {
  return element?.textContent.trim() ?? '';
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
    return shownText(this.document.querySelector(selector));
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

  async settle(): Promise<void> {
    for (let turn = 0; turn < 5; turn += 1) {
      await this.wait(0);
    }
  }

  async pause(times = 1): Promise<void> {
    for (let turn = 0; turn < times; turn += 1) {
      await this.wait(20);
      await this.settle();
    }
  }

  async click(selector: string): Promise<void> {
    this.one(selector).click();
    await this.pause();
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
    await this.pause();
  }

  async startQuietCheck(): Promise<void> {
    const timer = this.fake.timers.find(({ repeats }) => repeats);
    assert.ok(timer, '裏で確かめるタイマーが無い');
    timer.run();
    await this.pause();
  }

  async quietCheck(): Promise<void> {
    await this.startQuietCheck();
    await this.pause(5);
  }

  async prepareReaders(): Promise<void> {
    this.fake.timers
      .filter((timer) => !timer.repeats && timer.ms === PREPARE_AFTER_MS)
      .forEach((timer) => {
        timer.run();
      });
    await this.pause();
  }

  callsOf(command: string) {
    return this.fake.calls.filter((call) => call.command === command);
  }

  private async wait(ms: number): Promise<void> {
    const { window } = this.fake;
    await new Promise((resolve) => window.setTimeout(resolve, ms));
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
  const storage = Object.fromEntries(
    [LIBRARY_KEY, PERSIST_KEY].flatMap((key) => {
      const value = app.saved(key);
      return value === null ? [] : [[key, value]];
    }),
  ) as Record<string, string>;
  return openApp({ replies, storage });
}
