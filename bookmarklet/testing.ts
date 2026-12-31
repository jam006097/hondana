export function fieldOf(items: object[], name: string): unknown[] {
  return items.map((item) => (item as Record<string, unknown>)[name]);
}
