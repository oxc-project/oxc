import type { Span } from "./location.ts";
import type { Token } from "./tokens.ts";
import type { Comment } from "./comments.ts";

import type { VisitorObject as Visitor } from "../generated/visitor.d.ts";
export type { Visitor };

// Hook function that runs before traversal.
// If returns `false`, traversal is skipped for the rule.
export type BeforeHook = (this: void) => boolean | void;

// Hook function that runs after traversal.
export type AfterHook = (this: void) => void;

// Visitor object returned by a `Rule`'s `createOnce` function.
export type VisitorWithHooks = Visitor & {
  before?: BeforeHook;
  after?: AfterHook;
};

// AST node type.
export interface Node extends Span {}

export type NodeOrToken = Node | Token | Comment;

// Buffer with typed array views of itself stored as properties.
// Raw transfer buffers are always backed by an `ArrayBuffer` (not a `SharedArrayBuffer`).
// The buffer always starts at the start of its `ArrayBuffer` (`byteOffset` is 0),
// so positions in the buffer are also positions in the `ArrayBuffer`.
export interface BufferWithArrays extends Uint8Array<ArrayBuffer> {
  int32: Int32Array;
  float64: Float64Array;
}
