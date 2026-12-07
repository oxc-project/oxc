// Copied from https://github.com/microsoft/TypeScript/blob/d85767abfd83880cea17cea70f9913e9c4496dcc/src/compiler/factory/emitHelpers.ts#L744-L753
// Copyright (c) Microsoft Corporation. Licensed under the Apache License, Version 2.0; see LICENSE-typescript.
// Modified by Oxc to export the helper as a module.

function __decorateMetadata(k, v) {
  if (typeof Reflect === "object" && typeof Reflect.metadata === "function") return Reflect.metadata(k, v);
};

(module.exports = __decorateMetadata),
  (module.exports.__esModule = true),
  (module.exports["default"] = module.exports);
