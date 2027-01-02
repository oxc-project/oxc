export namespace N {
  export declare const a: number;
  export declare let b: string;
  export declare namespace Inner {
    const c: boolean;
  }
  export declare type T = number;
  export declare interface I {
    d: number;
  }
  export declare function f(): void;
}

export namespace Outer.Nested {
  export declare var e: number;
}

export declare type Top = number;
export declare interface TopInterface {}
