// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/raw_transfer/mod.rs`.

import type { ModuleKind, Program } from "./types.d.ts";

type BufferViews = {
  uint8: Uint8Array;
  int32: Int32Array;
  float64: Float64Array;
};

export declare function deserializeProgramOnly(
  buffer: BufferViews,
  sourceText: string,
  sourceStartPosInput: number,
  sourceByteLen: number,
): Program;

export declare function deserializeSourceTypeOnly(buffer: BufferViews): ModuleKind;

export declare function resetBuffer(): void;
