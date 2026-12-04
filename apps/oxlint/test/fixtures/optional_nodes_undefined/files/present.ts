"use strict";

// Control cases: the same optional nodes, but present, so the plugin reports objects
// (or strings, for `directive` and `accessibility`).

foo<string>();
new Bar<number>();
tag<number>`x`;

function fn<T>(): T {}

const arrow = <T>(x: T): T => x;

class Klass<T> extends Base<number> {
  private method(): void {}
  public prop: string = "x";
}

enum Enum {
  Member = 1,
}

type Alias<T> = T;

type Param<T extends string = "a"> = T;

interface Interface {
  method<T>(): void;
}

function rest(...args: string[]) {}

let typedIdentifier: string;

const { x, ...restPattern }: any = obj;
