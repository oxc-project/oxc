// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/raw_transfer.rs`.

import type * as ESTree from "@oxc-project/types";

type BufferWithArrays = Uint8Array & {
  int32: Int32Array;
  float64: Float64Array;
};

export declare function deserialize(
  buffer: BufferWithArrays,
  sourceText: string,
  sourceStartPos: number,
  sourceByteLen: number,
  metadata?: number[],
): ESTree.Program;

export declare function resetBuffer(): void;
