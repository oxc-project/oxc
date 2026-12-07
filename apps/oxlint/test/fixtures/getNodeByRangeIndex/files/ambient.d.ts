// `TSModuleDeclaration` nodes where optional visitor-key fields are `undefined`:
// `attributes` is `undefined` for ambient modules without a `with` clause,
// `body` is `undefined` for bodyless ambient modules.

declare module "foo" {
  export const bar: 1;
}

declare namespace ns {
  export const baz: 1;
}

declare module "*.css";

declare module "*.json" with { type: "json" } {}
