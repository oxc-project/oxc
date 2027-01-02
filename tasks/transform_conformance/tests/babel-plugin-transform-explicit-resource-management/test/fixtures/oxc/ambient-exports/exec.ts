export declare const JSON: { parse(text: string): unknown };
export declare class Map {
  set(key: string, value: unknown): void;
  get(key: string): unknown;
}
await using resource = null;
export const result = new Map();
result.set("id", JSON.parse("42"));
expect(result.get("id")).toBe(42);
