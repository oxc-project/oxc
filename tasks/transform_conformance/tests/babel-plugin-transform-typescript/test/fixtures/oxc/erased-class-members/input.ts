import { key, hidden } from "./keys";
abstract class C {
  abstract [hidden](): void;
  [key](arg: string): string;
  [key](arg: number): number;
  [key](arg: string | number) { return arg; }
}
