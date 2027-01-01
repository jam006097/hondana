import type { DOMWindow } from 'jsdom';

interface Timer {
  id: number;
  run: () => void;
  at: number;
  every: number | null;
}

export class FakeClock {
  ran = 0;
  private now = 0;
  private lastId = 0;
  private timers: Timer[] = [];

  installOn(window: DOMWindow): void {
    const clear = (id: number) => {
      this.timers = this.timers.filter((timer) => timer.id !== id);
    };
    Object.assign(window, {
      setTimeout: (run: () => void, ms = 0) => this.add(run, ms, null),
      setInterval: (run: () => void, ms = 0) => this.add(run, ms, ms),
      clearTimeout: clear,
      clearInterval: clear,
    });
  }

  repeating(): number {
    return this.timers.filter((timer) => timer.every !== null).length;
  }

  advance(ms: number): void {
    const until = this.now + ms;
    for (let due = this.next(until); due; due = this.next(until)) {
      this.now = due.at;
      this.timers = this.timers.filter((timer) => timer !== due);
      if (due.every !== null) {
        this.timers.push({ ...due, at: due.at + Math.max(due.every, 1) });
      }
      this.ran += 1;
      due.run();
    }
    this.now = until;
  }

  private add(run: () => void, ms: number, every: number | null): number {
    this.lastId += 1;
    this.timers.push({ id: this.lastId, run, at: this.now + ms, every });
    return this.lastId;
  }

  private next(until: number): Timer | undefined {
    return this.timers
      .filter((timer) => timer.at <= until)
      .sort((a, b) => a.at - b.at || a.id - b.id)[0];
  }
}
