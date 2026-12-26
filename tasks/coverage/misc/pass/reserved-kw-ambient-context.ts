export {};

declare let f: (package: number) => interface;
class C { declare field: package; }

declare function f2(package: number): interface;

declare class C2 { field: package; }

export declare type Identity<await> = await;
export declare function await(): void;
