export declare function f(// keep
): void;
declare function g(// keep
): void;
export interface I {
  foo(/** @deprecated */): void;
}
export declare /* keep */ class C {}
export abstract /* keep */ class A {}
export declare /* first */ abstract /* second */ class B {}
export declare /* keep */ namespace N { type T = string }
export declare /* keep */ enum E { X }
export const /* keep */ enum F { X }
export declare /* first */ const /* second */ enum G { X }
export declare /* keep */ interface I {}
export declare /* keep */ type T = string;
export declare /* keep */ module "m" {}
export declare /* keep */ global {}
export declare module "n" with {
  /* attributes */
} {}
