import type { Span } from "./location.ts";
import type { Token } from "./tokens.ts";
import type { Comment } from "./comments.ts";

import type { VisitorObject as Visitor } from "../generated/visitor.d.ts";
export type { Visitor };

// Hook function that runs before traversal.
// If returns `false`, traversal is skipped for the rule.
export type BeforeHook = () => boolean | void;

// Hook function that runs after traversal.
export type AfterHook = () => void;

// Visitor object returned by a `Rule`'s `createOnce` function.
export type VisitorWithHooks = Visitor & {
  before?: BeforeHook;
  after?: AfterHook;
};

// AST node type.
export interface Node extends Span {}

export type NodeOrToken = Node | Token | Comment;

// Raw transfer buffer, as typed array views of its `ArrayBuffer`.
// Raw transfer buffers are always backed by an `ArrayBuffer` (not a `SharedArrayBuffer`).
// The views always start at the start of the `ArrayBuffer` (`byteOffset` is 0),
// so positions in the views are also positions in the `ArrayBuffer`.
//
// The views are properties of a plain object, not of the `Uint8Array`. Adding properties to
// a typed array would change its map (V8's hidden class), and make the initial `Uint8Array` map
// unstable. V8 can only track the type of object properties containing objects with stable maps.
export interface BufferViews {
  uint8: Uint8Array<ArrayBuffer>;
  int32: Int32Array;
  float64: Float64Array;
}
