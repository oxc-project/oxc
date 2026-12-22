// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/raw_transfer/mod.rs`.

import type * as ESTree from "@oxc-project/types";

type BufferViews = {
  uint8: Uint8Array;
  int32: Int32Array;
  float64: Float64Array;
};

export declare function deserialize(
  buffer: BufferViews,
  sourceText: string,
  sourceByteLen: number,
): ESTree.Program;

export declare function resetBuffer(): void;
