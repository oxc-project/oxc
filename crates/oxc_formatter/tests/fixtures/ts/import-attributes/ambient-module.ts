// An ambient module's attributes print as an import's do
declare module "./some/very/long/path/to/a/module/that/is/long/enough/to/break.css" with { type: "css" };
import css from "./some/very/long/path/to/a/module/that/is/long/enough/to/break.css" with { type: "css" };
declare module "*.collapse" with {
  type: "css" } {}
declare module "*.two" with { type: "sqlite"; embed: "true" } {}
declare module "./some/very/long/path/to/a/module/that/is/long/enough/to.sqlite" with { type: "sqlite"; embed: "true" } {}
declare module "*.asi" with {
  type: "sqlite"
  embed: "true"
};
declare module "*.quoted" with { "type": "css", "x-y": "z" };
declare module "*.empty" with {} {}
declare module "*.empty-comment" with { /* c */ } {}
declare module "*.empty-line-comment" with {
  // c
};
declare module "*.inner" with { /* c */ type: "css" /* d */ } {}
import blank from "blank" with {
  type: "sqlite",

  embed: "true",
};
declare module "*.blank" with {
  type: "sqlite"

  embed: "true"
} {}
