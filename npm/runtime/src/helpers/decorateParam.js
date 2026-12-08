// Copied from https://github.com/microsoft/TypeScript/blob/d85767abfd83880cea17cea70f9913e9c4496dcc/src/compiler/factory/emitHelpers.ts#L755-L764
// Copyright (c) Microsoft Corporation. Licensed under the Apache License, Version 2.0; see LICENSE-typescript.
// Modified by Oxc to export the helper as a module.

function __decorateParam(paramIndex, decorator) {
  return function (target, key) {
    decorator(target, key, paramIndex);
  };
}

(module.exports = __decorateParam),
  (module.exports.__esModule = true),
  (module.exports["default"] = module.exports);
