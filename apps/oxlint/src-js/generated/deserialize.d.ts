// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/raw_transfer.rs`.

import type { Program } from "./types.d.ts";

type BufferWithArrays = Uint8Array & {
  int32: Int32Array;
  float64: Float64Array;
};

export declare function deserializeProgramOnly(
  buffer: BufferWithArrays,
  sourceText: string,
  sourceStartPosInput: number,
  sourceByteLen: number,
): Program;

export declare function deserializeProgramShellOnly(
  buffer: BufferWithArrays,
  onNeedBody: (program: Program) => Program["body"],
  onSetBody: (program: Program) => void,
): Program;

export declare function populateProgramBodyOnly(
  program: Program,
  buffer: BufferWithArrays,
  sourceText: string,
  sourceStartPosInput: number,
  sourceByteLen: number,
): Program["body"];

export declare function resetBuffer(): void;
