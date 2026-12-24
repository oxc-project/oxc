import { dec, key } from "./lib";
const C = class {
  @dec [key]!: string;
  @dec method(@dec arg: number) {}
};
