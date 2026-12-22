// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/raw_transfer.rs`.

let uint8,
  int32,
  float64,
  sourceText,
  sourceTextLatin,
  sourceStartPos = 0,
  firstNonAsciiPos = 0,
  lastNonAsciiCharEndPos = 0,
  parent = null;

const { fromCharCode } = String,
  { utf8Slice, latin1Slice } = Buffer.prototype,
  // Arrays used by `deserializeStrSlow` for passing to `String.fromCharCode`.
  // These arrays are reused over and over, avoiding allocating a new temporary array for each string.
  stringDecodeArrays = Array(65).fill(null);
for (let i = 0; i <= 64; i++) stringDecodeArrays[i] = Array(i).fill(0);

export const deserialize = (buffer, sourceText, sourceStartPos, sourceByteLen) =>
    deserializeWith(buffer, sourceText, sourceStartPos, sourceByteLen, deserializeRawTransferData),
  resetBuffer = () => {
    // Clear buffer and source text strings to allow them to be garbage collected
    uint8 = int32 = float64 = sourceText = sourceTextLatin = void 0;
  };

const deserializeWith = (
    buffer,
    sourceTextInput,
    sourceStartPosInput,
    sourceByteLen,
    deserialize,
  ) => {
    uint8 = buffer;
    int32 = buffer.int32;
    float64 = buffer.float64;
    sourceText = sourceTextInput;
    sourceStartPos = sourceStartPosInput;
    // Get positions of first non-ASCII byte, and end of last non-ASCII character, in source region.
    // Rust side writes their offsets relative to start of source text into `RawTransferMetadata`.
    // If source text is all ASCII, they're the end and the start of source text respectively.
    // Source text is after all other strings in the buffer, so strings which start at or after
    // `lastNonAsciiCharEndPos` are within source text, and all ASCII.
    // Strings within source text which end at or before `firstNonAsciiPos` are also all ASCII.
    // These strings can be sliced from `sourceTextLatin`.
    firstNonAsciiPos = sourceStartPos + int32[536870893];
    lastNonAsciiCharEndPos = sourceStartPos + int32[536870894];
    sourceTextLatin =
      sourceText.length === sourceByteLen
        ? sourceText
        : latin1Slice.call(uint8, sourceStartPos, sourceStartPos + sourceByteLen);
    buffer = deserialize(int32[536870890]);
    resetBuffer();
    return buffer;
  },
  deserializeProgram = (pos) => {
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1];
    start = parent = {
      type: "Program",
      body: null,
      sourceType: deserializeModuleKind(pos + 145),
      hashbang: null,
      start,
      end,
      range: [start, end],
      parent: null,
    };
    start.hashbang = deserializeOptionHashbang(pos + 56);
    end = deserializeVecDirective(pos + 88);
    start.body = deserializeVecStatement(pos + 112, end);
    parent = null;
    return start;
  },
  deserializeExpression = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeBooleanLiteral(payloadPos);
      case 1:
        return deserializeNullLiteral(payloadPos);
      case 2:
        return deserializeNumericLiteral(payloadPos);
      case 3:
        return deserializeBigIntLiteral(payloadPos);
      case 4:
        return deserializeRegExpLiteral(payloadPos);
      case 5:
        return deserializeStringLiteral(payloadPos);
      case 6:
        return deserializeTemplateLiteral(payloadPos);
      case 7:
        return deserializeIdentifierReference(payloadPos);
      case 8:
        return deserializeSuper(payloadPos);
      case 9:
        return deserializeArrayExpression(payloadPos);
      case 10:
        return deserializeArrowFunctionExpression(payloadPos);
      case 11:
        return deserializeAssignmentExpression(payloadPos);
      case 12:
        return deserializeAwaitExpression(payloadPos);
      case 13:
        return deserializeBinaryExpression(payloadPos);
      case 14:
        return deserializeCallExpression(payloadPos);
      case 15:
        return deserializeChainExpression(payloadPos);
      case 16:
        return deserializeClass(payloadPos);
      case 17:
        return deserializeConditionalExpression(payloadPos);
      case 18:
        return deserializeFunction(payloadPos);
      case 19:
        return deserializeImportExpression(payloadPos);
      case 20:
        return deserializeLogicalExpression(payloadPos);
      case 21:
        return deserializeNewExpression(payloadPos);
      case 22:
        return deserializeObjectExpression(payloadPos);
      case 23:
        return deserializeParenthesizedExpression(payloadPos);
      case 24:
        return deserializeSequenceExpression(payloadPos);
      case 25:
        return deserializeTaggedTemplateExpression(payloadPos);
      case 26:
        return deserializeThisExpression(payloadPos);
      case 27:
        return deserializeUnaryExpression(payloadPos);
      case 28:
        return deserializeUpdateExpression(payloadPos);
      case 29:
        return deserializeYieldExpression(payloadPos);
      case 30:
        return deserializePrivateInExpression(payloadPos);
      case 31:
        return deserializeImportMeta(payloadPos);
      case 32:
        return deserializeNewTarget(payloadPos);
      case 33:
        return deserializeJSXElement(payloadPos);
      case 34:
        return deserializeJSXFragment(payloadPos);
      case 35:
        return deserializeTSAsExpression(payloadPos);
      case 36:
        return deserializeTSSatisfiesExpression(payloadPos);
      case 37:
        return deserializeTSTypeAssertion(payloadPos);
      case 38:
        return deserializeTSNonNullExpression(payloadPos);
      case 39:
        return deserializeTSInstantiationExpression(payloadPos);
      case 40:
        return deserializeV8IntrinsicExpression(payloadPos);
      case 48:
        return deserializeComputedMemberExpression(payloadPos);
      case 49:
        return deserializeStaticMemberExpression(payloadPos);
      case 50:
        return deserializePrivateFieldExpression(payloadPos);
      default:
        return null;
    }
  },
  deserializeIdentifierName = (pos) => {
    let start;
    start = int32[(pos >> 2) + 4];
    let nameStrLen = int32[(pos >> 2) + 6];
    return {
      type: "Identifier",
      decorators: [],
      name:
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, nameStrLen)
          : deserializeStrSlow(start, nameStrLen),
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeIdentifierReference = (pos) => {
    let start;
    start = int32[(pos >> 2) + 4];
    let nameStrLen = int32[(pos >> 2) + 6];
    return {
      type: "Identifier",
      decorators: [],
      name:
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, nameStrLen)
          : deserializeStrSlow(start, nameStrLen),
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeBindingIdentifier = (pos) => {
    let start;
    start = int32[(pos >> 2) + 4];
    let nameStrLen = int32[(pos >> 2) + 6];
    return {
      type: "Identifier",
      decorators: [],
      name:
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, nameStrLen)
          : deserializeStrSlow(start, nameStrLen),
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeLabelIdentifier = (pos) => {
    let start;
    start = int32[(pos >> 2) + 4];
    let nameStrLen = int32[(pos >> 2) + 6];
    return {
      type: "Identifier",
      decorators: [],
      name:
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, nameStrLen)
          : deserializeStrSlow(start, nameStrLen),
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeThisExpression = (pos) => {
    let start;
    return {
      type: "ThisExpression",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeArrayExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ArrayExpression",
      elements: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.elements = deserializeVecArrayExpressionElement(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeArrayExpressionElement = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeBooleanLiteral(payloadPos);
      case 1:
        return deserializeNullLiteral(payloadPos);
      case 2:
        return deserializeNumericLiteral(payloadPos);
      case 3:
        return deserializeBigIntLiteral(payloadPos);
      case 4:
        return deserializeRegExpLiteral(payloadPos);
      case 5:
        return deserializeStringLiteral(payloadPos);
      case 6:
        return deserializeTemplateLiteral(payloadPos);
      case 7:
        return deserializeIdentifierReference(payloadPos);
      case 8:
        return deserializeSuper(payloadPos);
      case 9:
        return deserializeArrayExpression(payloadPos);
      case 10:
        return deserializeArrowFunctionExpression(payloadPos);
      case 11:
        return deserializeAssignmentExpression(payloadPos);
      case 12:
        return deserializeAwaitExpression(payloadPos);
      case 13:
        return deserializeBinaryExpression(payloadPos);
      case 14:
        return deserializeCallExpression(payloadPos);
      case 15:
        return deserializeChainExpression(payloadPos);
      case 16:
        return deserializeClass(payloadPos);
      case 17:
        return deserializeConditionalExpression(payloadPos);
      case 18:
        return deserializeFunction(payloadPos);
      case 19:
        return deserializeImportExpression(payloadPos);
      case 20:
        return deserializeLogicalExpression(payloadPos);
      case 21:
        return deserializeNewExpression(payloadPos);
      case 22:
        return deserializeObjectExpression(payloadPos);
      case 23:
        return deserializeParenthesizedExpression(payloadPos);
      case 24:
        return deserializeSequenceExpression(payloadPos);
      case 25:
        return deserializeTaggedTemplateExpression(payloadPos);
      case 26:
        return deserializeThisExpression(payloadPos);
      case 27:
        return deserializeUnaryExpression(payloadPos);
      case 28:
        return deserializeUpdateExpression(payloadPos);
      case 29:
        return deserializeYieldExpression(payloadPos);
      case 30:
        return deserializePrivateInExpression(payloadPos);
      case 31:
        return deserializeImportMeta(payloadPos);
      case 32:
        return deserializeNewTarget(payloadPos);
      case 33:
        return deserializeJSXElement(payloadPos);
      case 34:
        return deserializeJSXFragment(payloadPos);
      case 35:
        return deserializeTSAsExpression(payloadPos);
      case 36:
        return deserializeTSSatisfiesExpression(payloadPos);
      case 37:
        return deserializeTSTypeAssertion(payloadPos);
      case 38:
        return deserializeTSNonNullExpression(payloadPos);
      case 39:
        return deserializeTSInstantiationExpression(payloadPos);
      case 40:
        return deserializeV8IntrinsicExpression(payloadPos);
      case 48:
        return deserializeComputedMemberExpression(payloadPos);
      case 49:
        return deserializeStaticMemberExpression(payloadPos);
      case 50:
        return deserializePrivateFieldExpression(payloadPos);
      case 64:
        return deserializeSpreadElement(payloadPos);
      default:
        return null;
    }
  },
  deserializeObjectExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ObjectExpression",
      properties: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.properties = deserializeVecObjectPropertyKind(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeObjectPropertyKind = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeObjectProperty(payloadPos);
      case 1:
        return deserializeObjectMethodProperty(payloadPos);
      case 2:
        return deserializeSpreadElement(payloadPos);
      default:
        return null;
    }
  },
  deserializeObjectProperty = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "Property",
      kind: "init",
      key: null,
      value: null,
      method: false,
      shorthand: uint8[pos + 12] === 1,
      computed: uint8[pos + 16] < 64,
      optional: false,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.key = deserializePropertyKey(pos + 16);
    start.value = deserializeExpression(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeObjectMethodProperty = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "Property",
      kind: deserializeObjectMethodKind(pos + 12),
      key: null,
      value: null,
      method: uint8[pos + 12] === 0,
      shorthand: false,
      computed: uint8[pos + 16] < 64,
      optional: false,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.key = deserializePropertyKey(pos + 16);
    start.value = deserializeFunction(int32[(pos >> 2) + 8]);
    parent = previousParent;
    return start;
  },
  deserializeObjectMethodKind = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "init";
      case 1:
        return "get";
      case 2:
        return "set";
      default:
        return null;
    }
  },
  deserializePropertyKey = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeBooleanLiteral(payloadPos);
      case 1:
        return deserializeNullLiteral(payloadPos);
      case 2:
        return deserializeNumericLiteral(payloadPos);
      case 3:
        return deserializeBigIntLiteral(payloadPos);
      case 4:
        return deserializeRegExpLiteral(payloadPos);
      case 5:
        return deserializeStringLiteral(payloadPos);
      case 6:
        return deserializeTemplateLiteral(payloadPos);
      case 7:
        return deserializeIdentifierReference(payloadPos);
      case 8:
        return deserializeSuper(payloadPos);
      case 9:
        return deserializeArrayExpression(payloadPos);
      case 10:
        return deserializeArrowFunctionExpression(payloadPos);
      case 11:
        return deserializeAssignmentExpression(payloadPos);
      case 12:
        return deserializeAwaitExpression(payloadPos);
      case 13:
        return deserializeBinaryExpression(payloadPos);
      case 14:
        return deserializeCallExpression(payloadPos);
      case 15:
        return deserializeChainExpression(payloadPos);
      case 16:
        return deserializeClass(payloadPos);
      case 17:
        return deserializeConditionalExpression(payloadPos);
      case 18:
        return deserializeFunction(payloadPos);
      case 19:
        return deserializeImportExpression(payloadPos);
      case 20:
        return deserializeLogicalExpression(payloadPos);
      case 21:
        return deserializeNewExpression(payloadPos);
      case 22:
        return deserializeObjectExpression(payloadPos);
      case 23:
        return deserializeParenthesizedExpression(payloadPos);
      case 24:
        return deserializeSequenceExpression(payloadPos);
      case 25:
        return deserializeTaggedTemplateExpression(payloadPos);
      case 26:
        return deserializeThisExpression(payloadPos);
      case 27:
        return deserializeUnaryExpression(payloadPos);
      case 28:
        return deserializeUpdateExpression(payloadPos);
      case 29:
        return deserializeYieldExpression(payloadPos);
      case 30:
        return deserializePrivateInExpression(payloadPos);
      case 31:
        return deserializeImportMeta(payloadPos);
      case 32:
        return deserializeNewTarget(payloadPos);
      case 33:
        return deserializeJSXElement(payloadPos);
      case 34:
        return deserializeJSXFragment(payloadPos);
      case 35:
        return deserializeTSAsExpression(payloadPos);
      case 36:
        return deserializeTSSatisfiesExpression(payloadPos);
      case 37:
        return deserializeTSTypeAssertion(payloadPos);
      case 38:
        return deserializeTSNonNullExpression(payloadPos);
      case 39:
        return deserializeTSInstantiationExpression(payloadPos);
      case 40:
        return deserializeV8IntrinsicExpression(payloadPos);
      case 48:
        return deserializeComputedMemberExpression(payloadPos);
      case 49:
        return deserializeStaticMemberExpression(payloadPos);
      case 50:
        return deserializePrivateFieldExpression(payloadPos);
      case 64:
        return deserializeIdentifierName(payloadPos);
      case 65:
        return deserializeStringLiteral(payloadPos);
      case 66:
        return deserializeNumericLiteral(payloadPos);
      case 67:
        return deserializeBigIntLiteral(payloadPos);
      case 68:
        return deserializePrivateIdentifier(payloadPos);
      default:
        return null;
    }
  },
  deserializeTemplateLiteral = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TemplateLiteral",
      quasis: null,
      expressions: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.quasis = deserializeVecTemplateElement(pos + 16);
    start.expressions = deserializeVecExpression(pos + 40);
    parent = previousParent;
    return start;
  },
  deserializeTaggedTemplateExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TaggedTemplateExpression",
      tag: null,
      typeArguments: null,
      quasi: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.tag = deserializeExpression(pos + 16);
    start.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    start.quasi = deserializeTemplateLiteral(pos + 40);
    parent = previousParent;
    return start;
  },
  deserializeTemplateElement = (pos) => {
    let tail = uint8[pos + 12] === 1,
      start = int32[pos >> 2] - 1,
      end = int32[(pos >> 2) + 1] + 2 - tail;
    return {
      type: "TemplateElement",
      value: deserializeTemplateElementValue(pos + 16),
      tail,
      start,
      end,
      range: [start, end],
      parent,
    };
  },
  deserializeTemplateElementValue = (pos) => {
    let rawStrPos = int32[pos >> 2],
      rawStrLen = int32[(pos >> 2) + 2];
    return {
      raw:
        rawStrPos >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(rawStrPos - sourceStartPos, rawStrLen)
          : deserializeStrSlow(rawStrPos, rawStrLen),
      cooked: deserializeOptionJSStr(pos + 16),
    };
  },
  deserializeComputedMemberExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "MemberExpression",
      object: null,
      property: null,
      optional: uint8[pos + 12] === 1,
      computed: true,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.object = deserializeExpression(pos + 16);
    start.property = deserializeExpression(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeStaticMemberExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "MemberExpression",
      object: null,
      property: null,
      optional: uint8[pos + 12] === 1,
      computed: false,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.object = deserializeExpression(pos + 16);
    start.property = deserializeIdentifierName(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializePrivateFieldExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "MemberExpression",
      object: null,
      property: null,
      optional: uint8[pos + 12] === 1,
      computed: false,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.object = deserializeExpression(pos + 16);
    start.property = deserializePrivateIdentifier(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeCallExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "CallExpression",
      callee: null,
      typeArguments: null,
      arguments: null,
      optional: uint8[pos + 12] === 1,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.callee = deserializeExpression(pos + 16);
    start.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    start.arguments = deserializeVecArgument(pos + 40);
    parent = previousParent;
    return start;
  },
  deserializeNewExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "NewExpression",
      callee: null,
      typeArguments: null,
      arguments: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.callee = deserializeExpression(pos + 16);
    start.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    start.arguments = deserializeVecArgument(pos + 40);
    parent = previousParent;
    return start;
  },
  deserializeImportMeta = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "MetaProperty",
      meta: null,
      property: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    end = int32[pos >> 2];
    let importEnd = int32[(pos >> 2) + 1] === 0 ? 0 : end + 6;
    end = {
      type: "Identifier",
      decorators: [],
      name: "import",
      optional: false,
      typeAnnotation: null,
      start: end,
      end: importEnd,
      range: [end, importEnd],
      parent,
    };
    pos = int32[(pos >> 2) + 1];
    importEnd = pos === 0 ? 0 : pos - 4;
    pos = {
      type: "Identifier",
      decorators: [],
      name: "meta",
      optional: false,
      typeAnnotation: null,
      start: importEnd,
      end: pos,
      range: [importEnd, pos],
      parent,
    };
    start.meta = end;
    start.property = pos;
    parent = previousParent;
    return start;
  },
  deserializeNewTarget = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "MetaProperty",
      meta: null,
      property: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    end = int32[pos >> 2];
    let newEnd = int32[(pos >> 2) + 1] === 0 ? 0 : end + 3;
    end = {
      type: "Identifier",
      decorators: [],
      name: "new",
      optional: false,
      typeAnnotation: null,
      start: end,
      end: newEnd,
      range: [end, newEnd],
      parent,
    };
    pos = int32[(pos >> 2) + 1];
    newEnd = pos === 0 ? 0 : pos - 6;
    pos = {
      type: "Identifier",
      decorators: [],
      name: "target",
      optional: false,
      typeAnnotation: null,
      start: newEnd,
      end: pos,
      range: [newEnd, pos],
      parent,
    };
    start.meta = end;
    start.property = pos;
    parent = previousParent;
    return start;
  },
  deserializeSpreadElement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "SpreadElement",
      argument: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeArgument = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeBooleanLiteral(payloadPos);
      case 1:
        return deserializeNullLiteral(payloadPos);
      case 2:
        return deserializeNumericLiteral(payloadPos);
      case 3:
        return deserializeBigIntLiteral(payloadPos);
      case 4:
        return deserializeRegExpLiteral(payloadPos);
      case 5:
        return deserializeStringLiteral(payloadPos);
      case 6:
        return deserializeTemplateLiteral(payloadPos);
      case 7:
        return deserializeIdentifierReference(payloadPos);
      case 8:
        return deserializeSuper(payloadPos);
      case 9:
        return deserializeArrayExpression(payloadPos);
      case 10:
        return deserializeArrowFunctionExpression(payloadPos);
      case 11:
        return deserializeAssignmentExpression(payloadPos);
      case 12:
        return deserializeAwaitExpression(payloadPos);
      case 13:
        return deserializeBinaryExpression(payloadPos);
      case 14:
        return deserializeCallExpression(payloadPos);
      case 15:
        return deserializeChainExpression(payloadPos);
      case 16:
        return deserializeClass(payloadPos);
      case 17:
        return deserializeConditionalExpression(payloadPos);
      case 18:
        return deserializeFunction(payloadPos);
      case 19:
        return deserializeImportExpression(payloadPos);
      case 20:
        return deserializeLogicalExpression(payloadPos);
      case 21:
        return deserializeNewExpression(payloadPos);
      case 22:
        return deserializeObjectExpression(payloadPos);
      case 23:
        return deserializeParenthesizedExpression(payloadPos);
      case 24:
        return deserializeSequenceExpression(payloadPos);
      case 25:
        return deserializeTaggedTemplateExpression(payloadPos);
      case 26:
        return deserializeThisExpression(payloadPos);
      case 27:
        return deserializeUnaryExpression(payloadPos);
      case 28:
        return deserializeUpdateExpression(payloadPos);
      case 29:
        return deserializeYieldExpression(payloadPos);
      case 30:
        return deserializePrivateInExpression(payloadPos);
      case 31:
        return deserializeImportMeta(payloadPos);
      case 32:
        return deserializeNewTarget(payloadPos);
      case 33:
        return deserializeJSXElement(payloadPos);
      case 34:
        return deserializeJSXFragment(payloadPos);
      case 35:
        return deserializeTSAsExpression(payloadPos);
      case 36:
        return deserializeTSSatisfiesExpression(payloadPos);
      case 37:
        return deserializeTSTypeAssertion(payloadPos);
      case 38:
        return deserializeTSNonNullExpression(payloadPos);
      case 39:
        return deserializeTSInstantiationExpression(payloadPos);
      case 40:
        return deserializeV8IntrinsicExpression(payloadPos);
      case 48:
        return deserializeComputedMemberExpression(payloadPos);
      case 49:
        return deserializeStaticMemberExpression(payloadPos);
      case 50:
        return deserializePrivateFieldExpression(payloadPos);
      case 64:
        return deserializeSpreadElement(payloadPos);
      default:
        return null;
    }
  },
  deserializeUpdateExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "UpdateExpression",
      operator: deserializeUpdateOperator(pos + 12),
      prefix: uint8[pos + 13] === 1,
      argument: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.argument = deserializeSimpleAssignmentTarget(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeUnaryExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "UnaryExpression",
      operator: deserializeUnaryOperator(pos + 12),
      argument: null,
      prefix: true,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeBinaryExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "BinaryExpression",
      left: null,
      operator: deserializeBinaryOperator(pos + 12),
      right: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.left = deserializeExpression(pos + 16);
    start.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializePrivateInExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "BinaryExpression",
      left: null,
      operator: "in",
      right: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.left = deserializePrivateIdentifier(pos + 16);
    start.right = deserializeExpression(pos + 48);
    parent = previousParent;
    return start;
  },
  deserializeLogicalExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "LogicalExpression",
      left: null,
      operator: deserializeLogicalOperator(pos + 12),
      right: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.left = deserializeExpression(pos + 16);
    start.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeConditionalExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ConditionalExpression",
      test: null,
      consequent: null,
      alternate: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.test = deserializeExpression(pos + 16);
    start.consequent = deserializeExpression(pos + 32);
    start.alternate = deserializeExpression(pos + 48);
    parent = previousParent;
    return start;
  },
  deserializeAssignmentExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "AssignmentExpression",
      operator: deserializeAssignmentOperator(pos + 12),
      left: null,
      right: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.left = deserializeAssignmentTarget(pos + 16);
    start.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeAssignmentTarget = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeIdentifierReference(payloadPos);
      case 1:
        return deserializeTSAsExpression(payloadPos);
      case 2:
        return deserializeTSSatisfiesExpression(payloadPos);
      case 3:
        return deserializeTSNonNullExpression(payloadPos);
      case 4:
        return deserializeTSTypeAssertion(payloadPos);
      case 8:
        return deserializeArrayAssignmentTarget(payloadPos);
      case 9:
        return deserializeObjectAssignmentTarget(payloadPos);
      case 48:
        return deserializeComputedMemberExpression(payloadPos);
      case 49:
        return deserializeStaticMemberExpression(payloadPos);
      case 50:
        return deserializePrivateFieldExpression(payloadPos);
      default:
        return null;
    }
  },
  deserializeSimpleAssignmentTarget = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeIdentifierReference(payloadPos);
      case 1:
        return deserializeTSAsExpression(payloadPos);
      case 2:
        return deserializeTSSatisfiesExpression(payloadPos);
      case 3:
        return deserializeTSNonNullExpression(payloadPos);
      case 4:
        return deserializeTSTypeAssertion(payloadPos);
      case 48:
        return deserializeComputedMemberExpression(payloadPos);
      case 49:
        return deserializeStaticMemberExpression(payloadPos);
      case 50:
        return deserializePrivateFieldExpression(payloadPos);
      default:
        return null;
    }
  },
  deserializeArrayAssignmentTarget = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ArrayPattern",
      decorators: [],
      elements: null,
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    end = deserializeVecArrayAssignmentTargetElement(pos + 16);
    pos = deserializeOptionBoxAssignmentTargetRest(pos + 40);
    pos !== null && end.push(pos);
    start.elements = end;
    parent = previousParent;
    return start;
  },
  deserializeObjectAssignmentTarget = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ObjectPattern",
      decorators: [],
      properties: null,
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    end = deserializeVecAssignmentTargetProperty(pos + 16);
    pos = deserializeOptionBoxAssignmentTargetRest(pos + 40);
    pos !== null && end.push(pos);
    start.properties = end;
    parent = previousParent;
    return start;
  },
  deserializeAssignmentTargetRest = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "RestElement",
      decorators: [],
      argument: null,
      optional: false,
      typeAnnotation: null,
      value: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.argument = deserializeAssignmentTarget(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeArrayAssignmentTargetElement = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeIdentifierReference(payloadPos);
      case 1:
        return deserializeTSAsExpression(payloadPos);
      case 2:
        return deserializeTSSatisfiesExpression(payloadPos);
      case 3:
        return deserializeTSNonNullExpression(payloadPos);
      case 4:
        return deserializeTSTypeAssertion(payloadPos);
      case 8:
        return deserializeArrayAssignmentTarget(payloadPos);
      case 9:
        return deserializeObjectAssignmentTarget(payloadPos);
      case 16:
        return deserializeAssignmentTargetWithDefault(payloadPos);
      case 48:
        return deserializeComputedMemberExpression(payloadPos);
      case 49:
        return deserializeStaticMemberExpression(payloadPos);
      case 50:
        return deserializePrivateFieldExpression(payloadPos);
      default:
        return null;
    }
  },
  deserializeAssignmentTargetMaybeDefault = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeIdentifierReference(payloadPos);
      case 1:
        return deserializeTSAsExpression(payloadPos);
      case 2:
        return deserializeTSSatisfiesExpression(payloadPos);
      case 3:
        return deserializeTSNonNullExpression(payloadPos);
      case 4:
        return deserializeTSTypeAssertion(payloadPos);
      case 8:
        return deserializeArrayAssignmentTarget(payloadPos);
      case 9:
        return deserializeObjectAssignmentTarget(payloadPos);
      case 16:
        return deserializeAssignmentTargetWithDefault(payloadPos);
      case 48:
        return deserializeComputedMemberExpression(payloadPos);
      case 49:
        return deserializeStaticMemberExpression(payloadPos);
      case 50:
        return deserializePrivateFieldExpression(payloadPos);
      default:
        return null;
    }
  },
  deserializeAssignmentTargetWithDefault = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "AssignmentPattern",
      decorators: [],
      left: null,
      right: null,
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.left = deserializeAssignmentTarget(pos + 16);
    start.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeAssignmentTargetProperty = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeAssignmentTargetPropertyIdentifier(payloadPos);
      case 1:
        return deserializeAssignmentTargetPropertyProperty(payloadPos);
      default:
        return null;
    }
  },
  deserializeAssignmentTargetPropertyIdentifier = (pos) => {
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      previousParent = parent,
      node = (parent = {
        type: "Property",
        kind: "init",
        key: null,
        value: null,
        method: false,
        shorthand: true,
        computed: false,
        optional: false,
        start,
        end,
        range: [start, end],
        parent,
      }),
      key = deserializeIdentifierReference(pos + 16),
      // Clone `key`
      keyStart,
      keyEnd;
    keyStart = {
      type: "Identifier",
      decorators: [],
      name: key.name,
      optional: false,
      typeAnnotation: null,
      start: (keyStart = key.start),
      end: (keyEnd = key.end),
      range: [keyStart, keyEnd],
      parent,
    };
    pos = deserializeOptionExpression(pos + 48);
    if (pos !== null) {
      keyEnd = keyStart;
      keyStart = {
        type: "AssignmentPattern",
        decorators: [],
        left: keyEnd,
        right: pos,
        optional: false,
        typeAnnotation: null,
        start,
        end,
        range: [start, end],
        parent,
      };
      keyEnd.parent = keyStart;
      pos.parent = keyStart;
    }
    node.key = key;
    node.value = keyStart;
    parent = previousParent;
    return node;
  },
  deserializeAssignmentTargetPropertyProperty = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "Property",
      kind: "init",
      key: null,
      value: null,
      method: false,
      shorthand: false,
      computed: uint8[pos + 16] < 64,
      optional: false,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.key = deserializePropertyKey(pos + 16);
    start.value = deserializeAssignmentTargetMaybeDefault(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeSequenceExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "SequenceExpression",
      expressions: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.expressions = deserializeVecExpression(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeSuper = (pos) => {
    let start;
    return {
      type: "Super",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeAwaitExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "AwaitExpression",
      argument: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeChainExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ChainExpression",
      expression: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.expression = deserializeChainElement(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeChainElement = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeCallExpression(payloadPos);
      case 1:
        return deserializeTSNonNullExpression(payloadPos);
      case 48:
        return deserializeComputedMemberExpression(payloadPos);
      case 49:
        return deserializeStaticMemberExpression(payloadPos);
      case 50:
        return deserializePrivateFieldExpression(payloadPos);
      default:
        return null;
    }
  },
  deserializeParenthesizedExpression = (pos) => {
    let node;
    {
      let end,
        previousParent = parent;
      node = parent = {
        type: "ParenthesizedExpression",
        expression: null,
        start: (node = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [node, end],
        parent,
      };
      node.expression = deserializeExpression(pos + 16);
      parent = previousParent;
    }
    return node;
  },
  deserializeStatement = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeBlockStatement(payloadPos);
      case 1:
        return deserializeBreakStatement(payloadPos);
      case 2:
        return deserializeContinueStatement(payloadPos);
      case 3:
        return deserializeDebuggerStatement(payloadPos);
      case 4:
        return deserializeDoWhileStatement(payloadPos);
      case 5:
        return deserializeEmptyStatement(payloadPos);
      case 6:
        return deserializeExpressionStatement(payloadPos);
      case 7:
        return deserializeForInStatement(payloadPos);
      case 8:
        return deserializeForOfStatement(payloadPos);
      case 9:
        return deserializeForStatement(payloadPos);
      case 10:
        return deserializeIfStatement(payloadPos);
      case 11:
        return deserializeLabeledStatement(payloadPos);
      case 12:
        return deserializeReturnStatement(payloadPos);
      case 13:
        return deserializeSwitchStatement(payloadPos);
      case 14:
        return deserializeThrowStatement(payloadPos);
      case 15:
        return deserializeTryStatement(payloadPos);
      case 16:
        return deserializeWhileStatement(payloadPos);
      case 17:
        return deserializeWithStatement(payloadPos);
      case 32:
        return deserializeVariableDeclaration(payloadPos);
      case 33:
        return deserializeFunction(payloadPos);
      case 34:
        return deserializeClass(payloadPos);
      case 35:
        return deserializeTSTypeAliasDeclaration(payloadPos);
      case 36:
        return deserializeTSInterfaceDeclaration(payloadPos);
      case 37:
        return deserializeTSEnumDeclaration(payloadPos);
      case 38:
        return deserializeTSExternalModuleDeclaration(payloadPos);
      case 39:
        return deserializeTSNamespaceDeclaration(payloadPos);
      case 40:
        return deserializeTSGlobalDeclaration(payloadPos);
      case 41:
        return deserializeTSImportEqualsDeclaration(payloadPos);
      case 64:
        return deserializeImportDeclaration(payloadPos);
      case 65:
        return deserializeExportAllDeclaration(payloadPos);
      case 66:
        return deserializeExportDefaultDeclaration(payloadPos);
      case 67:
        return deserializeExportDeclaration(payloadPos);
      case 68:
        return deserializeExportNamedDeclaration(payloadPos);
      case 69:
        return deserializeExportFromDeclaration(payloadPos);
      case 70:
        return deserializeTSExportAssignment(payloadPos);
      case 71:
        return deserializeTSNamespaceExportDeclaration(payloadPos);
      default:
        return null;
    }
  },
  deserializeDirective = (pos) => {
    let start, end;
    start = int32[(pos >> 2) + 16];
    end = int32[(pos >> 2) + 18];
    let previousParent = parent;
    start = parent = {
      type: "ExpressionStatement",
      expression: null,
      directive:
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, end)
          : deserializeStrSlow(start, end),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.expression = deserializeStringLiteral(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeHashbang = (pos) => {
    let start;
    start = int32[(pos >> 2) + 4];
    let valueStrLen = int32[(pos >> 2) + 6];
    return {
      type: "Hashbang",
      value:
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, valueStrLen)
          : deserializeStrSlow(start, valueStrLen),
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeBlockStatement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "BlockStatement",
      body: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.body = deserializeVecStatement(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeDeclaration = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 32:
        return deserializeVariableDeclaration(payloadPos);
      case 33:
        return deserializeFunction(payloadPos);
      case 34:
        return deserializeClass(payloadPos);
      case 35:
        return deserializeTSTypeAliasDeclaration(payloadPos);
      case 36:
        return deserializeTSInterfaceDeclaration(payloadPos);
      case 37:
        return deserializeTSEnumDeclaration(payloadPos);
      case 38:
        return deserializeTSExternalModuleDeclaration(payloadPos);
      case 39:
        return deserializeTSNamespaceDeclaration(payloadPos);
      case 40:
        return deserializeTSGlobalDeclaration(payloadPos);
      case 41:
        return deserializeTSImportEqualsDeclaration(payloadPos);
      default:
        return null;
    }
  },
  deserializeVariableDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "VariableDeclaration",
      kind: deserializeVariableDeclarationKind(pos + 12),
      declarations: null,
      declare: uint8[pos + 13] === 1,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.declarations = deserializeVecVariableDeclarator(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeVariableDeclarationKind = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "var";
      case 1:
        return "let";
      case 2:
        return "const";
      case 3:
        return "using";
      case 4:
        return "await using";
      default:
        return null;
    }
  },
  deserializeVariableDeclarator = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "VariableDeclarator",
      id: null,
      init: null,
      definite: uint8[pos + 12] === 1,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    end = deserializeBindingPattern(pos + 16);
    {
      let previousParent = parent;
      parent = end;
      let typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 32);
      if (typeAnnotation !== null) {
        end.typeAnnotation = typeAnnotation;
        end.range[1] = end.end = typeAnnotation.end;
      }
      parent = previousParent;
    }
    start.id = end;
    start.init = deserializeOptionExpression(pos + 40);
    parent = previousParent;
    return start;
  },
  deserializeEmptyStatement = (pos) => {
    let start;
    return {
      type: "EmptyStatement",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeExpressionStatement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ExpressionStatement",
      expression: null,
      directive: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeIfStatement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "IfStatement",
      test: null,
      consequent: null,
      alternate: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.test = deserializeExpression(pos + 16);
    start.consequent = deserializeStatement(pos + 32);
    start.alternate = deserializeOptionStatement(pos + 48);
    parent = previousParent;
    return start;
  },
  deserializeDoWhileStatement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "DoWhileStatement",
      body: null,
      test: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.body = deserializeStatement(pos + 16);
    start.test = deserializeExpression(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeWhileStatement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "WhileStatement",
      test: null,
      body: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.test = deserializeExpression(pos + 16);
    start.body = deserializeStatement(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeForStatement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ForStatement",
      init: null,
      test: null,
      update: null,
      body: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.init = deserializeOptionForStatementInit(pos + 16);
    start.test = deserializeOptionExpression(pos + 32);
    start.update = deserializeOptionExpression(pos + 48);
    start.body = deserializeStatement(pos + 64);
    parent = previousParent;
    return start;
  },
  deserializeForStatementInit = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeBooleanLiteral(payloadPos);
      case 1:
        return deserializeNullLiteral(payloadPos);
      case 2:
        return deserializeNumericLiteral(payloadPos);
      case 3:
        return deserializeBigIntLiteral(payloadPos);
      case 4:
        return deserializeRegExpLiteral(payloadPos);
      case 5:
        return deserializeStringLiteral(payloadPos);
      case 6:
        return deserializeTemplateLiteral(payloadPos);
      case 7:
        return deserializeIdentifierReference(payloadPos);
      case 8:
        return deserializeSuper(payloadPos);
      case 9:
        return deserializeArrayExpression(payloadPos);
      case 10:
        return deserializeArrowFunctionExpression(payloadPos);
      case 11:
        return deserializeAssignmentExpression(payloadPos);
      case 12:
        return deserializeAwaitExpression(payloadPos);
      case 13:
        return deserializeBinaryExpression(payloadPos);
      case 14:
        return deserializeCallExpression(payloadPos);
      case 15:
        return deserializeChainExpression(payloadPos);
      case 16:
        return deserializeClass(payloadPos);
      case 17:
        return deserializeConditionalExpression(payloadPos);
      case 18:
        return deserializeFunction(payloadPos);
      case 19:
        return deserializeImportExpression(payloadPos);
      case 20:
        return deserializeLogicalExpression(payloadPos);
      case 21:
        return deserializeNewExpression(payloadPos);
      case 22:
        return deserializeObjectExpression(payloadPos);
      case 23:
        return deserializeParenthesizedExpression(payloadPos);
      case 24:
        return deserializeSequenceExpression(payloadPos);
      case 25:
        return deserializeTaggedTemplateExpression(payloadPos);
      case 26:
        return deserializeThisExpression(payloadPos);
      case 27:
        return deserializeUnaryExpression(payloadPos);
      case 28:
        return deserializeUpdateExpression(payloadPos);
      case 29:
        return deserializeYieldExpression(payloadPos);
      case 30:
        return deserializePrivateInExpression(payloadPos);
      case 31:
        return deserializeImportMeta(payloadPos);
      case 32:
        return deserializeNewTarget(payloadPos);
      case 33:
        return deserializeJSXElement(payloadPos);
      case 34:
        return deserializeJSXFragment(payloadPos);
      case 35:
        return deserializeTSAsExpression(payloadPos);
      case 36:
        return deserializeTSSatisfiesExpression(payloadPos);
      case 37:
        return deserializeTSTypeAssertion(payloadPos);
      case 38:
        return deserializeTSNonNullExpression(payloadPos);
      case 39:
        return deserializeTSInstantiationExpression(payloadPos);
      case 40:
        return deserializeV8IntrinsicExpression(payloadPos);
      case 48:
        return deserializeComputedMemberExpression(payloadPos);
      case 49:
        return deserializeStaticMemberExpression(payloadPos);
      case 50:
        return deserializePrivateFieldExpression(payloadPos);
      case 64:
        return deserializeVariableDeclaration(payloadPos);
      default:
        return null;
    }
  },
  deserializeForInStatement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ForInStatement",
      left: null,
      right: null,
      body: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.left = deserializeForStatementLeft(pos + 16);
    start.right = deserializeExpression(pos + 32);
    start.body = deserializeStatement(pos + 48);
    parent = previousParent;
    return start;
  },
  deserializeForStatementLeft = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeIdentifierReference(payloadPos);
      case 1:
        return deserializeTSAsExpression(payloadPos);
      case 2:
        return deserializeTSSatisfiesExpression(payloadPos);
      case 3:
        return deserializeTSNonNullExpression(payloadPos);
      case 4:
        return deserializeTSTypeAssertion(payloadPos);
      case 8:
        return deserializeArrayAssignmentTarget(payloadPos);
      case 9:
        return deserializeObjectAssignmentTarget(payloadPos);
      case 16:
        return deserializeVariableDeclaration(payloadPos);
      case 48:
        return deserializeComputedMemberExpression(payloadPos);
      case 49:
        return deserializeStaticMemberExpression(payloadPos);
      case 50:
        return deserializePrivateFieldExpression(payloadPos);
      default:
        return null;
    }
  },
  deserializeForOfStatement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ForOfStatement",
      await: uint8[pos + 64] === 1,
      left: null,
      right: null,
      body: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.left = deserializeForStatementLeft(pos + 16);
    start.right = deserializeExpression(pos + 32);
    start.body = deserializeStatement(pos + 48);
    parent = previousParent;
    return start;
  },
  deserializeContinueStatement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ContinueStatement",
      label: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.label = deserializeOptionLabelIdentifier(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeBreakStatement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "BreakStatement",
      label: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.label = deserializeOptionLabelIdentifier(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeReturnStatement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ReturnStatement",
      argument: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.argument = deserializeOptionExpression(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeWithStatement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "WithStatement",
      object: null,
      body: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.object = deserializeExpression(pos + 16);
    start.body = deserializeStatement(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeSwitchStatement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "SwitchStatement",
      discriminant: null,
      cases: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.discriminant = deserializeExpression(pos + 16);
    start.cases = deserializeVecSwitchCase(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeSwitchCase = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "SwitchCase",
      test: null,
      consequent: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.test = deserializeOptionExpression(pos + 16);
    start.consequent = deserializeVecStatement(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeLabeledStatement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "LabeledStatement",
      label: null,
      body: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.label = deserializeLabelIdentifier(pos + 16);
    start.body = deserializeStatement(pos + 48);
    parent = previousParent;
    return start;
  },
  deserializeThrowStatement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ThrowStatement",
      argument: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTryStatement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TryStatement",
      block: null,
      handler: null,
      finalizer: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.block = deserializeBlockStatement(int32[(pos >> 2) + 4]);
    start.handler = deserializeOptionBoxCatchClause(pos + 24);
    start.finalizer = deserializeOptionBoxBlockStatement(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeCatchClause = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "CatchClause",
      param: null,
      body: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.param = deserializeOptionCatchParameter(pos + 16);
    start.body = deserializeBlockStatement(int32[(pos >> 2) + 14]);
    parent = previousParent;
    return start;
  },
  deserializeCatchParameter = (pos) => {
    let previousParent = parent,
      pattern = deserializeBindingPattern(pos + 16);
    parent = pattern;
    pos = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    pattern.typeAnnotation = pos;
    if (pos !== null) {
      pattern.end = pos.end;
      pattern.range[1] = pos.end;
    }
    parent = previousParent;
    return pattern;
  },
  deserializeDebuggerStatement = (pos) => {
    let start;
    return {
      type: "DebuggerStatement",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeBindingPattern = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeBindingIdentifier(payloadPos);
      case 1:
        return deserializeObjectPattern(payloadPos);
      case 2:
        return deserializeArrayPattern(payloadPos);
      case 3:
        return deserializeAssignmentPattern(payloadPos);
      default:
        return null;
    }
  },
  deserializeAssignmentPattern = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "AssignmentPattern",
      decorators: [],
      left: null,
      right: null,
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.left = deserializeBindingPattern(pos + 16);
    start.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeObjectPattern = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ObjectPattern",
      decorators: [],
      properties: null,
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    end = deserializeVecBindingProperty(pos + 16);
    pos = deserializeOptionBoxBindingRestElement(pos + 40);
    pos !== null && end.push(pos);
    start.properties = end;
    parent = previousParent;
    return start;
  },
  deserializeBindingProperty = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "Property",
      kind: "init",
      key: null,
      value: null,
      method: false,
      shorthand: uint8[pos + 12] === 1,
      computed: uint8[pos + 16] < 64,
      optional: false,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.key = deserializePropertyKey(pos + 16);
    start.value = deserializeBindingPattern(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeArrayPattern = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ArrayPattern",
      decorators: [],
      elements: null,
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    end = deserializeVecArrayPatternElement(pos + 16);
    pos = deserializeOptionBoxBindingRestElement(pos + 40);
    pos !== null && end.push(pos);
    start.elements = end;
    parent = previousParent;
    return start;
  },
  deserializeArrayPatternElement = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeBindingIdentifier(payloadPos);
      case 1:
        return deserializeObjectPattern(payloadPos);
      case 2:
        return deserializeArrayPattern(payloadPos);
      case 3:
        return deserializeAssignmentPattern(payloadPos);
      default:
        return null;
    }
  },
  deserializeBindingRestElement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "RestElement",
      decorators: [],
      argument: null,
      optional: false,
      typeAnnotation: null,
      value: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.argument = deserializeBindingPattern(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeFunction = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: deserializeFunctionType(pos + 88),
      id: null,
      generator: uint8[pos + 89] === 1,
      async: uint8[pos + 90] === 1,
      declare: uint8[pos + 91] === 1,
      typeParameters: null,
      params: null,
      returnType: null,
      body: null,
      expression: false,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    end = deserializeFormalParameters(int32[(pos >> 2) + 16]);
    {
      let thisParam = deserializeOptionBoxTSThisParameter(pos + 56);
      thisParam !== null && end.unshift(thisParam);
    }
    start.id = deserializeOptionBindingIdentifier(pos + 16);
    start.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 48);
    start.params = end;
    start.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 72);
    start.body = deserializeOptionBoxFunctionBody(pos + 80);
    parent = previousParent;
    return start;
  },
  deserializeFunctionType = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "FunctionDeclaration";
      case 1:
        return "FunctionExpression";
      case 2:
        return "TSDeclareFunction";
      case 3:
        return "TSEmptyBodyFunctionExpression";
      default:
        return null;
    }
  },
  deserializeFormalParameters = (pos) => {
    let params = deserializeVecFormalParameter(pos + 16);
    pos = int32[(pos >> 2) + 10];
    if (pos !== 0) {
      let start,
        end,
        previousParent = parent,
        rest = (parent = {
          type: "RestElement",
          decorators: [],
          argument: null,
          optional: false,
          typeAnnotation: null,
          value: null,
          start: (start = int32[(pos >> 2) + 10]),
          end: (end = int32[(pos >> 2) + 11]),
          range: [start, end],
          parent: previousParent,
        });
      rest.argument = deserializeBindingPattern(pos + 56);
      rest.decorators = deserializeVecDecorator(pos + 16);
      rest.decorators.length !== 0 && (start = rest.decorators[0].start);
      rest.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 72);
      rest.typeAnnotation !== null && (end = rest.typeAnnotation.end);
      rest.start = start;
      rest.end = end;
      rest.range = [start, end];
      params.push(rest);
      parent = previousParent;
    }
    return params;
  },
  deserializeFormalParameter = (pos) => {
    let readonly,
      override,
      assignEnd,
      param,
      previousParent = parent,
      hasInitializer = int32[(pos >> 2) + 16] !== 0;
    param = deserializeOptionTSAccessibility(pos + 13);
    readonly = uint8[pos + 14] === 1;
    override = uint8[pos + 15] === 1;
    if (param === null && !readonly && !override) {
      readonly = uint8[pos + 12] === 1;
      if (hasInitializer) {
        param = parent = {
          type: "AssignmentPattern",
          decorators: null,
          left: null,
          right: null,
          optional: readonly,
          typeAnnotation: null,
          start: (param = int32[pos >> 2]),
          end: (hasInitializer = int32[(pos >> 2) + 1]),
          range: [param, hasInitializer],
          parent: previousParent,
        };
        param.decorators = deserializeVecDecorator(pos + 16);
        param.left = deserializeBindingPattern(pos + 40);
        param.left.decorators = [];
        param.left.optional = false;
        parent = param.left;
        hasInitializer = deserializeOptionBoxTSTypeAnnotation(pos + 56);
        param.left.typeAnnotation = hasInitializer;
        if (hasInitializer !== null) {
          param.left.end = hasInitializer.end;
          param.left.range[1] = hasInitializer.end;
        }
        parent = param;
        param.right = deserializeOptionBoxExpression(pos + 64);
      } else {
        param = deserializeBindingPattern(pos + 40);
        param.parent = previousParent;
        parent = param;
        param.decorators = deserializeVecDecorator(pos + 16);
        param.optional = readonly;
        hasInitializer = deserializeOptionBoxTSTypeAnnotation(pos + 56);
        param.typeAnnotation = hasInitializer;
        if (hasInitializer !== null) {
          param.end = hasInitializer.end;
          param.range[1] = hasInitializer.end;
        } else if (readonly) {
          param.end = int32[(pos >> 2) + 1];
          param.range[1] = int32[(pos >> 2) + 1];
        }
        parent = previousParent;
      }
    } else {
      param = parent = {
        type: "TSParameterProperty",
        accessibility: param,
        decorators: null,
        override,
        parameter: null,
        readonly,
        static: false,
        start: (param = int32[pos >> 2]),
        end: (readonly = int32[(pos >> 2) + 1]),
        range: [param, readonly],
        parent: previousParent,
      };
      param.decorators = deserializeVecDecorator(pos + 16);
      if (hasInitializer) {
        hasInitializer = deserializeBindingPattern(pos + 40);
        readonly = deserializeOptionBoxExpression(pos + 64);
        override = parent = {
          type: "AssignmentPattern",
          decorators: [],
          left: null,
          right: null,
          optional: false,
          typeAnnotation: null,
          start: (override = hasInitializer.start),
          end: (assignEnd = readonly.end),
          range: [override, assignEnd],
          parent: param,
        };
        override.left = hasInitializer;
        hasInitializer.parent = override;
        hasInitializer.decorators = [];
        hasInitializer.optional = false;
        parent = hasInitializer;
        pos = deserializeOptionBoxTSTypeAnnotation(pos + 56);
        hasInitializer.typeAnnotation = pos;
        if (pos !== null) {
          hasInitializer.end = pos.end;
          hasInitializer.range[1] = pos.end;
        }
        parent = override;
        override.right = readonly;
        readonly !== null && (readonly.parent = override);
        param.parameter = override;
      } else {
        param.parameter = deserializeBindingPattern(pos + 40);
        param.parameter.decorators = [];
        hasInitializer = uint8[pos + 12] === 1;
        param.parameter.optional = hasInitializer;
        parent = param.parameter;
        readonly = deserializeOptionBoxTSTypeAnnotation(pos + 56);
        param.parameter.typeAnnotation = readonly;
        if (readonly !== null) {
          param.parameter.end = readonly.end;
          param.parameter.range[1] = readonly.end;
        } else if (hasInitializer) {
          pos = int32[(pos >> 2) + 1];
          param.parameter.end = pos;
          param.parameter.range[1] = pos;
        }
        parent = param;
      }
    }
    parent = previousParent;
    return param;
  },
  deserializeFunctionBody = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "BlockStatement",
      body: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.body =
      int32[(pos >> 2) + 6] === 0
        ? deserializeVecStatement(pos + 40)
        : deserializeVecStatement(pos + 40, deserializeVecDirective(pos + 16));
    parent = previousParent;
    return start;
  },
  deserializeArrowFunctionBody = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeBooleanLiteral(payloadPos);
      case 1:
        return deserializeNullLiteral(payloadPos);
      case 2:
        return deserializeNumericLiteral(payloadPos);
      case 3:
        return deserializeBigIntLiteral(payloadPos);
      case 4:
        return deserializeRegExpLiteral(payloadPos);
      case 5:
        return deserializeStringLiteral(payloadPos);
      case 6:
        return deserializeTemplateLiteral(payloadPos);
      case 7:
        return deserializeIdentifierReference(payloadPos);
      case 8:
        return deserializeSuper(payloadPos);
      case 9:
        return deserializeArrayExpression(payloadPos);
      case 10:
        return deserializeArrowFunctionExpression(payloadPos);
      case 11:
        return deserializeAssignmentExpression(payloadPos);
      case 12:
        return deserializeAwaitExpression(payloadPos);
      case 13:
        return deserializeBinaryExpression(payloadPos);
      case 14:
        return deserializeCallExpression(payloadPos);
      case 15:
        return deserializeChainExpression(payloadPos);
      case 16:
        return deserializeClass(payloadPos);
      case 17:
        return deserializeConditionalExpression(payloadPos);
      case 18:
        return deserializeFunction(payloadPos);
      case 19:
        return deserializeImportExpression(payloadPos);
      case 20:
        return deserializeLogicalExpression(payloadPos);
      case 21:
        return deserializeNewExpression(payloadPos);
      case 22:
        return deserializeObjectExpression(payloadPos);
      case 23:
        return deserializeParenthesizedExpression(payloadPos);
      case 24:
        return deserializeSequenceExpression(payloadPos);
      case 25:
        return deserializeTaggedTemplateExpression(payloadPos);
      case 26:
        return deserializeThisExpression(payloadPos);
      case 27:
        return deserializeUnaryExpression(payloadPos);
      case 28:
        return deserializeUpdateExpression(payloadPos);
      case 29:
        return deserializeYieldExpression(payloadPos);
      case 30:
        return deserializePrivateInExpression(payloadPos);
      case 31:
        return deserializeImportMeta(payloadPos);
      case 32:
        return deserializeNewTarget(payloadPos);
      case 33:
        return deserializeJSXElement(payloadPos);
      case 34:
        return deserializeJSXFragment(payloadPos);
      case 35:
        return deserializeTSAsExpression(payloadPos);
      case 36:
        return deserializeTSSatisfiesExpression(payloadPos);
      case 37:
        return deserializeTSTypeAssertion(payloadPos);
      case 38:
        return deserializeTSNonNullExpression(payloadPos);
      case 39:
        return deserializeTSInstantiationExpression(payloadPos);
      case 40:
        return deserializeV8IntrinsicExpression(payloadPos);
      case 48:
        return deserializeComputedMemberExpression(payloadPos);
      case 49:
        return deserializeStaticMemberExpression(payloadPos);
      case 50:
        return deserializePrivateFieldExpression(payloadPos);
      case 64:
        return deserializeFunctionBody(payloadPos);
      default:
        return null;
    }
  },
  deserializeArrowFunctionExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ArrowFunctionExpression",
      expression: uint8[pos + 40] !== 64,
      async: uint8[pos + 56] === 1,
      typeParameters: null,
      params: null,
      returnType: null,
      body: null,
      id: null,
      generator: false,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    start.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
    start.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    start.body = deserializeArrowFunctionBody(pos + 40);
    parent = previousParent;
    return start;
  },
  deserializeYieldExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "YieldExpression",
      delegate: uint8[pos + 12] === 1,
      argument: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.argument = deserializeOptionExpression(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeClass = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: deserializeClassType(pos + 136),
      decorators: null,
      id: null,
      typeParameters: null,
      superClass: null,
      superTypeArguments: null,
      implements: null,
      body: null,
      abstract: uint8[pos + 137] === 1,
      declare: uint8[pos + 138] === 1,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    end = deserializeOptionExpression(pos + 80);
    start.decorators = deserializeVecDecorator(pos + 16);
    start.id = deserializeOptionBindingIdentifier(pos + 40);
    start.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 72);
    start.superClass = end;
    start.superTypeArguments =
      end === null
        ? null
        : deserializeOptionBoxTSTypeParameterInstantiation(pos + 80 + (pos + 16 - pos));
    start.implements = deserializeVecTSClassImplements(pos + 104);
    start.body = deserializeClassBody(int32[(pos >> 2) + 32]);
    parent = previousParent;
    return start;
  },
  deserializeClassType = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "ClassDeclaration";
      case 1:
        return "ClassExpression";
      default:
        return null;
    }
  },
  deserializeClassBody = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ClassBody",
      body: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.body = deserializeVecClassElement(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeClassElement = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeStaticBlock(payloadPos);
      case 1:
        return deserializeMethodDefinition(payloadPos);
      case 2:
        return deserializePropertyDefinition(payloadPos);
      case 3:
        return deserializeAccessorProperty(payloadPos);
      case 4:
        return deserializeTSIndexSignature(payloadPos);
      default:
        return null;
    }
  },
  deserializeMethodDefinition = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: deserializeMethodDefinitionType(pos + 12),
      decorators: null,
      key: null,
      value: null,
      kind: deserializeMethodDefinitionKind(pos + 13),
      computed: uint8[pos + 40] < 64,
      static: uint8[pos + 14] === 1,
      override: uint8[pos + 15] === 1,
      optional: uint8[pos + 64] === 1,
      accessibility: deserializeOptionTSAccessibility(pos + 65),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.decorators = deserializeVecDecorator(pos + 16);
    start.key = deserializePropertyKey(pos + 40);
    start.value = deserializeFunction(int32[(pos >> 2) + 14]);
    parent = previousParent;
    return start;
  },
  deserializeMethodDefinitionType = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "MethodDefinition";
      case 1:
        return "TSAbstractMethodDefinition";
      default:
        return null;
    }
  },
  deserializePropertyDefinition = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: deserializePropertyDefinitionType(pos + 12),
      decorators: null,
      key: null,
      typeAnnotation: null,
      value: null,
      computed: uint8[pos + 40] < 64,
      static: uint8[pos + 13] === 1,
      declare: uint8[pos + 14] === 1,
      override: uint8[pos + 15] === 1,
      optional: uint8[pos + 80] === 1,
      definite: uint8[pos + 81] === 1,
      readonly: uint8[pos + 82] === 1,
      accessibility: deserializeOptionTSAccessibility(pos + 83),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.decorators = deserializeVecDecorator(pos + 16);
    start.key = deserializePropertyKey(pos + 40);
    start.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
    start.value = deserializeOptionExpression(pos + 64);
    parent = previousParent;
    return start;
  },
  deserializePropertyDefinitionType = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "PropertyDefinition";
      case 1:
        return "TSAbstractPropertyDefinition";
      default:
        return null;
    }
  },
  deserializeMethodDefinitionKind = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "constructor";
      case 1:
        return "method";
      case 2:
        return "get";
      case 3:
        return "set";
      default:
        return null;
    }
  },
  deserializePrivateIdentifier = (pos) => {
    let start;
    start = int32[(pos >> 2) + 4];
    let nameStrLen = int32[(pos >> 2) + 6];
    return {
      type: "PrivateIdentifier",
      name:
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, nameStrLen)
          : deserializeStrSlow(start, nameStrLen),
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeStaticBlock = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "StaticBlock",
      body: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.body = deserializeVecStatement(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeAccessorPropertyType = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "AccessorProperty";
      case 1:
        return "TSAbstractAccessorProperty";
      default:
        return null;
    }
  },
  deserializeAccessorProperty = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: deserializeAccessorPropertyType(pos + 12),
      decorators: null,
      key: null,
      typeAnnotation: null,
      value: null,
      computed: uint8[pos + 40] < 64,
      static: uint8[pos + 13] === 1,
      override: uint8[pos + 14] === 1,
      definite: uint8[pos + 15] === 1,
      accessibility: deserializeOptionTSAccessibility(pos + 80),
      declare: false,
      optional: false,
      readonly: false,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.decorators = deserializeVecDecorator(pos + 16);
    start.key = deserializePropertyKey(pos + 40);
    start.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
    start.value = deserializeOptionExpression(pos + 64);
    parent = previousParent;
    return start;
  },
  deserializeImportExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ImportExpression",
      source: null,
      options: null,
      phase: deserializeOptionImportPhase(pos + 12),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.source = deserializeExpression(pos + 16);
    start.options = deserializeOptionExpression(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeImportDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ImportDeclaration",
      specifiers: null,
      source: null,
      phase: deserializeOptionImportPhase(pos + 12),
      attributes: null,
      importKind: deserializeImportOrExportKind(pos + 13),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    end = deserializeOptionVecImportDeclarationSpecifier(pos + 16);
    end === null && (end = []);
    let withClause = deserializeOptionBoxWithClause(pos + 88);
    start.specifiers = end;
    start.source = deserializeStringLiteral(pos + 40);
    start.attributes = withClause === null ? [] : withClause.attributes;
    parent = previousParent;
    return start;
  },
  deserializeImportPhase = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "source";
      case 1:
        return "defer";
      default:
        return null;
    }
  },
  deserializeImportDeclarationSpecifier = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeImportSpecifier(payloadPos);
      case 1:
        return deserializeImportDefaultSpecifier(payloadPos);
      case 2:
        return deserializeImportNamespaceSpecifier(payloadPos);
      default:
        return null;
    }
  },
  deserializeImportSpecifier = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ImportSpecifier",
      imported: null,
      local: null,
      importKind: deserializeImportOrExportKind(pos + 12),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.imported = deserializeModuleExportName(pos + 16);
    start.local = deserializeBindingIdentifier(pos + 72);
    parent = previousParent;
    return start;
  },
  deserializeImportDefaultSpecifier = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ImportDefaultSpecifier",
      local: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.local = deserializeBindingIdentifier(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeImportNamespaceSpecifier = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ImportNamespaceSpecifier",
      local: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.local = deserializeBindingIdentifier(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeWithClause = (pos) => ({ attributes: deserializeVecImportAttribute(pos + 16) }),
  deserializeImportAttribute = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ImportAttribute",
      key: null,
      value: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.key = deserializeImportAttributeKey(pos + 16);
    start.value = deserializeStringLiteral(pos + 72);
    parent = previousParent;
    return start;
  },
  deserializeImportAttributeKey = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return deserializeIdentifierName(pos + 8);
      case 1:
        return deserializeStringLiteral(pos + 8);
      default:
        return null;
    }
  },
  deserializeExportDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ExportNamedDeclaration",
      declaration: null,
      specifiers: [],
      source: null,
      exportKind: null,
      attributes: [],
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    pos = deserializeDeclaration(pos + 16);
    start.declaration = pos;
    start.exportKind =
      pos.declare === true
      || pos.type === "TSTypeAliasDeclaration"
      || pos.type === "TSInterfaceDeclaration"
        ? "type"
        : "value";
    parent = previousParent;
    return start;
  },
  deserializeExportNamedDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ExportNamedDeclaration",
      declaration: null,
      specifiers: null,
      source: null,
      exportKind: deserializeImportOrExportKind(pos + 12),
      attributes: [],
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.specifiers = deserializeVecExportSpecifier(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeExportFromDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ExportNamedDeclaration",
      declaration: null,
      specifiers: null,
      source: null,
      exportKind: deserializeImportOrExportKind(pos + 12),
      attributes: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    end = deserializeOptionBoxWithClause(pos + 88);
    start.specifiers = deserializeVecExportSpecifier(pos + 16);
    start.source = deserializeStringLiteral(pos + 40);
    start.attributes = end === null ? [] : end.attributes;
    parent = previousParent;
    return start;
  },
  deserializeExportDefaultDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ExportDefaultDeclaration",
      declaration: null,
      exportKind: "value",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.declaration = deserializeExportDefaultDeclarationKind(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeExportAllDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ExportAllDeclaration",
      exported: null,
      source: null,
      attributes: null,
      exportKind: deserializeImportOrExportKind(pos + 12),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    end = deserializeOptionBoxWithClause(pos + 120);
    start.exported = deserializeOptionModuleExportName(pos + 16);
    start.source = deserializeStringLiteral(pos + 72);
    start.attributes = end === null ? [] : end.attributes;
    parent = previousParent;
    return start;
  },
  deserializeExportSpecifier = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "ExportSpecifier",
      local: null,
      exported: null,
      exportKind: deserializeImportOrExportKind(pos + 12),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.local = deserializeModuleExportName(pos + 16);
    start.exported = deserializeModuleExportName(pos + 72);
    parent = previousParent;
    return start;
  },
  deserializeExportDefaultDeclarationKind = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeBooleanLiteral(payloadPos);
      case 1:
        return deserializeNullLiteral(payloadPos);
      case 2:
        return deserializeNumericLiteral(payloadPos);
      case 3:
        return deserializeBigIntLiteral(payloadPos);
      case 4:
        return deserializeRegExpLiteral(payloadPos);
      case 5:
        return deserializeStringLiteral(payloadPos);
      case 6:
        return deserializeTemplateLiteral(payloadPos);
      case 7:
        return deserializeIdentifierReference(payloadPos);
      case 8:
        return deserializeSuper(payloadPos);
      case 9:
        return deserializeArrayExpression(payloadPos);
      case 10:
        return deserializeArrowFunctionExpression(payloadPos);
      case 11:
        return deserializeAssignmentExpression(payloadPos);
      case 12:
        return deserializeAwaitExpression(payloadPos);
      case 13:
        return deserializeBinaryExpression(payloadPos);
      case 14:
        return deserializeCallExpression(payloadPos);
      case 15:
        return deserializeChainExpression(payloadPos);
      case 16:
        return deserializeClass(payloadPos);
      case 17:
        return deserializeConditionalExpression(payloadPos);
      case 18:
        return deserializeFunction(payloadPos);
      case 19:
        return deserializeImportExpression(payloadPos);
      case 20:
        return deserializeLogicalExpression(payloadPos);
      case 21:
        return deserializeNewExpression(payloadPos);
      case 22:
        return deserializeObjectExpression(payloadPos);
      case 23:
        return deserializeParenthesizedExpression(payloadPos);
      case 24:
        return deserializeSequenceExpression(payloadPos);
      case 25:
        return deserializeTaggedTemplateExpression(payloadPos);
      case 26:
        return deserializeThisExpression(payloadPos);
      case 27:
        return deserializeUnaryExpression(payloadPos);
      case 28:
        return deserializeUpdateExpression(payloadPos);
      case 29:
        return deserializeYieldExpression(payloadPos);
      case 30:
        return deserializePrivateInExpression(payloadPos);
      case 31:
        return deserializeImportMeta(payloadPos);
      case 32:
        return deserializeNewTarget(payloadPos);
      case 33:
        return deserializeJSXElement(payloadPos);
      case 34:
        return deserializeJSXFragment(payloadPos);
      case 35:
        return deserializeTSAsExpression(payloadPos);
      case 36:
        return deserializeTSSatisfiesExpression(payloadPos);
      case 37:
        return deserializeTSTypeAssertion(payloadPos);
      case 38:
        return deserializeTSNonNullExpression(payloadPos);
      case 39:
        return deserializeTSInstantiationExpression(payloadPos);
      case 40:
        return deserializeV8IntrinsicExpression(payloadPos);
      case 48:
        return deserializeComputedMemberExpression(payloadPos);
      case 49:
        return deserializeStaticMemberExpression(payloadPos);
      case 50:
        return deserializePrivateFieldExpression(payloadPos);
      case 64:
        return deserializeFunction(payloadPos);
      case 65:
        return deserializeClass(payloadPos);
      case 66:
        return deserializeTSInterfaceDeclaration(payloadPos);
      default:
        return null;
    }
  },
  deserializeModuleExportName = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return deserializeIdentifierName(pos + 8);
      case 1:
        return deserializeIdentifierReference(pos + 8);
      case 2:
        return deserializeStringLiteral(pos + 8);
      default:
        return null;
    }
  },
  deserializeV8IntrinsicExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "V8IntrinsicExpression",
      name: null,
      arguments: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.name = deserializeIdentifierName(pos + 16);
    start.arguments = deserializeVecArgument(pos + 48);
    parent = previousParent;
    return start;
  },
  deserializeBooleanLiteral = (pos) => {
    let value = uint8[pos + 12] === 1,
      start = int32[pos >> 2];
    pos = int32[(pos >> 2) + 1];
    let previousParent = parent,
      node = (parent = {
        type: "Literal",
        value,
        raw: null,
        start,
        end: pos,
        range: [start, pos],
        parent,
      });
    node.raw = start === 0 && pos === 0 ? null : value + "";
    parent = previousParent;
    return node;
  },
  deserializeNullLiteral = (pos) => {
    let start = int32[pos >> 2];
    pos = int32[(pos >> 2) + 1];
    return {
      type: "Literal",
      value: null,
      raw: start === 0 && pos === 0 ? null : "null",
      start,
      end: pos,
      range: [start, pos],
      parent,
    };
  },
  deserializeNumericLiteral = (pos) => {
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1];
    return {
      type: "Literal",
      value: float64[(pos >> 3) + 4],
      raw: int32[(pos >> 2) + 4] === 0 ? null : sourceText.slice(start, end),
      start,
      end,
      range: [start, end],
      parent,
    };
  },
  deserializeStringLiteral = (pos) => {
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      valueStrPos = int32[(pos >> 2) + 4],
      valueStrLen = int32[(pos >> 2) + 6];
    return {
      type: "Literal",
      value:
        valueStrPos >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(valueStrPos - sourceStartPos, valueStrLen)
          : deserializeJSStrSlow(pos + 16, valueStrPos, valueStrLen),
      raw: int32[(pos >> 2) + 8] === 0 ? null : sourceText.slice(start, end),
      start,
      end,
      range: [start, end],
      parent,
    };
  },
  deserializeBigIntLiteral = (pos) => {
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      bigint = deserializeStr(pos + 16);
    return {
      type: "Literal",
      value: BigInt(bigint),
      raw: int32[(pos >> 2) + 8] === 0 ? null : sourceText.slice(start, end),
      bigint,
      start,
      end,
      range: [start, end],
      parent,
    };
  },
  deserializeRegExpLiteral = (pos) => {
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      previousParent = parent;
    start = parent = {
      type: "Literal",
      value: null,
      raw: int32[(pos >> 2) + 12] === 0 ? null : sourceText.slice(start, end),
      regex: null,
      start,
      end,
      range: [start, end],
      parent,
    };
    pos = deserializeRegExp(pos + 16);
    end = null;
    try {
      end = new RegExp(pos.pattern, pos.flags);
    } catch {}
    start.value = end;
    start.regex = pos;
    parent = previousParent;
    return start;
  },
  deserializeRegExp = (pos) => {
    let patternStrPos = int32[pos >> 2],
      patternStrLen = int32[(pos >> 2) + 2];
    return {
      pattern:
        patternStrPos >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(patternStrPos - sourceStartPos, patternStrLen)
          : deserializeStrSlow(patternStrPos, patternStrLen),
      flags: deserializeRegExpFlags(pos + 24),
    };
  },
  deserializeRegExpFlags = (pos) => {
    pos = uint8[pos];
    let flags = "";
    // Alphabetical order
    pos & 64 && (flags += "d");
    pos & 1 && (flags += "g");
    pos & 2 && (flags += "i");
    pos & 4 && (flags += "m");
    pos & 8 && (flags += "s");
    pos & 16 && (flags += "u");
    pos & 128 && (flags += "v");
    pos & 32 && (flags += "y");
    return flags;
  },
  deserializeJSXElement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "JSXElement",
      openingElement: null,
      children: null,
      closingElement: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    end = deserializeOptionBoxJSXClosingElement(pos + 48);
    let openingElement = deserializeJSXOpeningElement(int32[(pos >> 2) + 4]);
    end === null && (openingElement.selfClosing = true);
    start.openingElement = openingElement;
    start.children = deserializeVecJSXChild(pos + 24);
    start.closingElement = end;
    parent = previousParent;
    return start;
  },
  deserializeJSXOpeningElement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "JSXOpeningElement",
      name: null,
      typeArguments: null,
      attributes: null,
      selfClosing: false,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.name = deserializeJSXElementName(pos + 16);
    start.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    start.attributes = deserializeVecJSXAttributeItem(pos + 40);
    parent = previousParent;
    return start;
  },
  deserializeJSXClosingElement = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "JSXClosingElement",
      name: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.name = deserializeJSXElementName(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeJSXFragment = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "JSXFragment",
      openingFragment: null,
      children: null,
      closingFragment: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.openingFragment = deserializeJSXOpeningFragment(pos + 16);
    start.children = deserializeVecJSXChild(pos + 32);
    start.closingFragment = deserializeJSXClosingFragment(pos + 56);
    parent = previousParent;
    return start;
  },
  deserializeJSXOpeningFragment = (pos) => {
    let start;
    return {
      type: "JSXOpeningFragment",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeJSXClosingFragment = (pos) => {
    let start;
    return {
      type: "JSXClosingFragment",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeJSXElementName = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return deserializeJSXIdentifier(int32[(pos >> 2) + 2]);
      case 1:
        pos = deserializeIdentifierReference(int32[(pos >> 2) + 2]);
        return {
          type: "JSXIdentifier",
          name: pos.name,
          start: pos.start,
          end: pos.end,
          range: pos.range,
          parent,
        };
      case 2:
        return deserializeJSXNamespacedName(int32[(pos >> 2) + 2]);
      case 3:
        return deserializeJSXMemberExpression(int32[(pos >> 2) + 2]);
      case 4:
        pos = deserializeThisExpression(int32[(pos >> 2) + 2]);
        return {
          type: "JSXIdentifier",
          name: "this",
          start: pos.start,
          end: pos.end,
          range: pos.range,
          parent,
        };
      default:
        return null;
    }
  },
  deserializeJSXNamespacedName = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "JSXNamespacedName",
      namespace: null,
      name: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.namespace = deserializeJSXIdentifier(pos + 16);
    start.name = deserializeJSXIdentifier(pos + 48);
    parent = previousParent;
    return start;
  },
  deserializeJSXMemberExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "JSXMemberExpression",
      object: null,
      property: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.object = deserializeJSXMemberExpressionObject(pos + 16);
    start.property = deserializeJSXIdentifier(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeJSXMemberExpressionObject = (pos) => {
    switch (uint8[pos]) {
      case 0:
        pos = deserializeIdentifierReference(int32[(pos >> 2) + 2]);
        return {
          type: "JSXIdentifier",
          name: pos.name,
          start: pos.start,
          end: pos.end,
          range: pos.range,
          parent,
        };
      case 1:
        return deserializeJSXMemberExpression(int32[(pos >> 2) + 2]);
      case 2:
        pos = deserializeThisExpression(int32[(pos >> 2) + 2]);
        return {
          type: "JSXIdentifier",
          name: "this",
          start: pos.start,
          end: pos.end,
          range: pos.range,
          parent,
        };
      default:
        return null;
    }
  },
  deserializeJSXExpressionContainer = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "JSXExpressionContainer",
      expression: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.expression = deserializeJSXExpression(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeJSXExpression = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeBooleanLiteral(payloadPos);
      case 1:
        return deserializeNullLiteral(payloadPos);
      case 2:
        return deserializeNumericLiteral(payloadPos);
      case 3:
        return deserializeBigIntLiteral(payloadPos);
      case 4:
        return deserializeRegExpLiteral(payloadPos);
      case 5:
        return deserializeStringLiteral(payloadPos);
      case 6:
        return deserializeTemplateLiteral(payloadPos);
      case 7:
        return deserializeIdentifierReference(payloadPos);
      case 8:
        return deserializeSuper(payloadPos);
      case 9:
        return deserializeArrayExpression(payloadPos);
      case 10:
        return deserializeArrowFunctionExpression(payloadPos);
      case 11:
        return deserializeAssignmentExpression(payloadPos);
      case 12:
        return deserializeAwaitExpression(payloadPos);
      case 13:
        return deserializeBinaryExpression(payloadPos);
      case 14:
        return deserializeCallExpression(payloadPos);
      case 15:
        return deserializeChainExpression(payloadPos);
      case 16:
        return deserializeClass(payloadPos);
      case 17:
        return deserializeConditionalExpression(payloadPos);
      case 18:
        return deserializeFunction(payloadPos);
      case 19:
        return deserializeImportExpression(payloadPos);
      case 20:
        return deserializeLogicalExpression(payloadPos);
      case 21:
        return deserializeNewExpression(payloadPos);
      case 22:
        return deserializeObjectExpression(payloadPos);
      case 23:
        return deserializeParenthesizedExpression(payloadPos);
      case 24:
        return deserializeSequenceExpression(payloadPos);
      case 25:
        return deserializeTaggedTemplateExpression(payloadPos);
      case 26:
        return deserializeThisExpression(payloadPos);
      case 27:
        return deserializeUnaryExpression(payloadPos);
      case 28:
        return deserializeUpdateExpression(payloadPos);
      case 29:
        return deserializeYieldExpression(payloadPos);
      case 30:
        return deserializePrivateInExpression(payloadPos);
      case 31:
        return deserializeImportMeta(payloadPos);
      case 32:
        return deserializeNewTarget(payloadPos);
      case 33:
        return deserializeJSXElement(payloadPos);
      case 34:
        return deserializeJSXFragment(payloadPos);
      case 35:
        return deserializeTSAsExpression(payloadPos);
      case 36:
        return deserializeTSSatisfiesExpression(payloadPos);
      case 37:
        return deserializeTSTypeAssertion(payloadPos);
      case 38:
        return deserializeTSNonNullExpression(payloadPos);
      case 39:
        return deserializeTSInstantiationExpression(payloadPos);
      case 40:
        return deserializeV8IntrinsicExpression(payloadPos);
      case 48:
        return deserializeComputedMemberExpression(payloadPos);
      case 49:
        return deserializeStaticMemberExpression(payloadPos);
      case 50:
        return deserializePrivateFieldExpression(payloadPos);
      case 64:
        return deserializeJSXEmptyExpression(payloadPos);
      default:
        return null;
    }
  },
  deserializeJSXEmptyExpression = (pos) => {
    let start;
    return {
      type: "JSXEmptyExpression",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeJSXAttributeItem = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeJSXAttribute(payloadPos);
      case 1:
        return deserializeJSXSpreadAttribute(payloadPos);
      default:
        return null;
    }
  },
  deserializeJSXAttribute = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "JSXAttribute",
      name: null,
      value: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.name = deserializeJSXAttributeName(pos + 16);
    start.value = deserializeOptionJSXAttributeValue(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeJSXSpreadAttribute = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "JSXSpreadAttribute",
      argument: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeJSXAttributeName = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeJSXIdentifier(payloadPos);
      case 1:
        return deserializeJSXNamespacedName(payloadPos);
      default:
        return null;
    }
  },
  deserializeJSXAttributeValue = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeStringLiteral(payloadPos);
      case 1:
        return deserializeJSXExpressionContainer(payloadPos);
      case 2:
        return deserializeJSXElement(payloadPos);
      case 3:
        return deserializeJSXFragment(payloadPos);
      default:
        return null;
    }
  },
  deserializeJSXIdentifier = (pos) => {
    let start;
    start = int32[(pos >> 2) + 4];
    let nameStrLen = int32[(pos >> 2) + 6];
    return {
      type: "JSXIdentifier",
      name:
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, nameStrLen)
          : deserializeStrSlow(start, nameStrLen),
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeJSXChild = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeJSXText(payloadPos);
      case 1:
        return deserializeJSXElement(payloadPos);
      case 2:
        return deserializeJSXFragment(payloadPos);
      case 3:
        return deserializeJSXExpressionContainer(payloadPos);
      case 4:
        return deserializeJSXSpreadChild(payloadPos);
      default:
        return null;
    }
  },
  deserializeJSXSpreadChild = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "JSXSpreadChild",
      expression: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeJSXText = (pos) => {
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      valueStrPos = int32[(pos >> 2) + 4],
      valueStrLen = int32[(pos >> 2) + 6];
    return {
      type: "JSXText",
      value:
        valueStrPos >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(valueStrPos - sourceStartPos, valueStrLen)
          : deserializeStrSlow(valueStrPos, valueStrLen),
      raw: int32[(pos >> 2) + 8] === 0 ? null : sourceText.slice(start, end),
      start,
      end,
      range: [start, end],
      parent,
    };
  },
  deserializeTSThisParameter = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "Identifier",
      decorators: [],
      name: "this",
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 24);
    parent = previousParent;
    return start;
  },
  deserializeTSEnumDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSEnumDeclaration",
      id: null,
      body: null,
      const: uint8[pos + 12] === 1,
      declare: uint8[pos + 13] === 1,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.id = deserializeBindingIdentifier(pos + 16);
    start.body = deserializeTSEnumBody(pos + 48);
    parent = previousParent;
    return start;
  },
  deserializeTSEnumBody = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSEnumBody",
      members: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.members = deserializeVecTSEnumMember(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSEnumMember = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSEnumMember",
      id: null,
      initializer: null,
      computed: uint8[pos + 16] > 1,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.id = deserializeTSEnumMemberName(pos + 16);
    start.initializer = deserializeOptionExpression(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeTSEnumMemberName = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeIdentifierName(payloadPos);
      case 1:
      case 2:
        return deserializeStringLiteral(payloadPos);
      case 3:
        return deserializeTemplateLiteral(payloadPos);
      default:
        return null;
    }
  },
  deserializeTSTypeAnnotation = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSTypeAnnotation",
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSLiteralType = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSLiteralType",
      literal: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.literal = deserializeTSLiteral(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSLiteral = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeBooleanLiteral(payloadPos);
      case 1:
        return deserializeNumericLiteral(payloadPos);
      case 2:
        return deserializeBigIntLiteral(payloadPos);
      case 3:
        return deserializeStringLiteral(payloadPos);
      case 4:
        return deserializeTemplateLiteral(payloadPos);
      case 5:
        return deserializeUnaryExpression(payloadPos);
      default:
        return null;
    }
  },
  deserializeTSType = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeTSAnyKeyword(payloadPos);
      case 1:
        return deserializeTSBigIntKeyword(payloadPos);
      case 2:
        return deserializeTSBooleanKeyword(payloadPos);
      case 3:
        return deserializeTSIntrinsicKeyword(payloadPos);
      case 4:
        return deserializeTSNeverKeyword(payloadPos);
      case 5:
        return deserializeTSNullKeyword(payloadPos);
      case 6:
        return deserializeTSNumberKeyword(payloadPos);
      case 7:
        return deserializeTSObjectKeyword(payloadPos);
      case 8:
        return deserializeTSStringKeyword(payloadPos);
      case 9:
        return deserializeTSSymbolKeyword(payloadPos);
      case 10:
        return deserializeTSThisType(payloadPos);
      case 11:
        return deserializeTSUndefinedKeyword(payloadPos);
      case 12:
        return deserializeTSUnknownKeyword(payloadPos);
      case 13:
        return deserializeTSVoidKeyword(payloadPos);
      case 14:
        return deserializeTSArrayType(payloadPos);
      case 15:
        return deserializeTSConditionalType(payloadPos);
      case 16:
        return deserializeTSConstructorType(payloadPos);
      case 17:
        return deserializeTSFunctionType(payloadPos);
      case 18:
        return deserializeTSImportType(payloadPos);
      case 19:
        return deserializeTSIndexedAccessType(payloadPos);
      case 20:
        return deserializeTSInferType(payloadPos);
      case 21:
        return deserializeTSIntersectionType(payloadPos);
      case 22:
        return deserializeTSLiteralType(payloadPos);
      case 23:
        return deserializeTSMappedType(payloadPos);
      case 24:
        return deserializeTSNamedTupleMember(payloadPos);
      case 26:
        return deserializeTSTemplateLiteralType(payloadPos);
      case 27:
        return deserializeTSTupleType(payloadPos);
      case 28:
        return deserializeTSTypeLiteral(payloadPos);
      case 29:
        return deserializeTSTypeOperator(payloadPos);
      case 30:
        return deserializeTSTypePredicate(payloadPos);
      case 31:
        return deserializeTSTypeQuery(payloadPos);
      case 32:
        return deserializeTSTypeReference(payloadPos);
      case 33:
        return deserializeTSUnionType(payloadPos);
      case 34:
        return deserializeTSParenthesizedType(payloadPos);
      case 35:
        return deserializeJSDocNullableType(payloadPos);
      case 36:
        return deserializeJSDocNonNullableType(payloadPos);
      case 37:
        return deserializeJSDocUnknownType(payloadPos);
      default:
        return null;
    }
  },
  deserializeTSConditionalType = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSConditionalType",
      checkType: null,
      extendsType: null,
      trueType: null,
      falseType: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.checkType = deserializeTSType(pos + 16);
    start.extendsType = deserializeTSType(pos + 32);
    start.trueType = deserializeTSType(pos + 48);
    start.falseType = deserializeTSType(pos + 64);
    parent = previousParent;
    return start;
  },
  deserializeTSUnionType = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSUnionType",
      types: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.types = deserializeVecTSType(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSIntersectionType = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSIntersectionType",
      types: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.types = deserializeVecTSType(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSParenthesizedType = (pos) => {
    let node;
    {
      let end,
        previousParent = parent;
      node = parent = {
        type: "TSParenthesizedType",
        typeAnnotation: null,
        start: (node = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [node, end],
        parent,
      };
      node.typeAnnotation = deserializeTSType(pos + 16);
      parent = previousParent;
    }
    return node;
  },
  deserializeTSTypeOperator = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSTypeOperator",
      operator: deserializeTSTypeOperatorOperator(pos + 12),
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSTypeOperatorOperator = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "keyof";
      case 1:
        return "unique";
      case 2:
        return "readonly";
      default:
        return null;
    }
  },
  deserializeTSArrayType = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSArrayType",
      elementType: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.elementType = deserializeTSType(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSIndexedAccessType = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSIndexedAccessType",
      objectType: null,
      indexType: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.objectType = deserializeTSType(pos + 16);
    start.indexType = deserializeTSType(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeTSTupleType = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSTupleType",
      elementTypes: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.elementTypes = deserializeVecTSTupleElement(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSNamedTupleMember = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSNamedTupleMember",
      label: null,
      elementType: null,
      optional: uint8[pos + 12] === 1,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.label = deserializeIdentifierName(pos + 16);
    start.elementType = deserializeTSTupleElement(pos + 48);
    parent = previousParent;
    return start;
  },
  deserializeTSOptionalType = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSOptionalType",
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSRestType = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSRestType",
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSTupleElement = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeTSAnyKeyword(payloadPos);
      case 1:
        return deserializeTSBigIntKeyword(payloadPos);
      case 2:
        return deserializeTSBooleanKeyword(payloadPos);
      case 3:
        return deserializeTSIntrinsicKeyword(payloadPos);
      case 4:
        return deserializeTSNeverKeyword(payloadPos);
      case 5:
        return deserializeTSNullKeyword(payloadPos);
      case 6:
        return deserializeTSNumberKeyword(payloadPos);
      case 7:
        return deserializeTSObjectKeyword(payloadPos);
      case 8:
        return deserializeTSStringKeyword(payloadPos);
      case 9:
        return deserializeTSSymbolKeyword(payloadPos);
      case 10:
        return deserializeTSThisType(payloadPos);
      case 11:
        return deserializeTSUndefinedKeyword(payloadPos);
      case 12:
        return deserializeTSUnknownKeyword(payloadPos);
      case 13:
        return deserializeTSVoidKeyword(payloadPos);
      case 14:
        return deserializeTSArrayType(payloadPos);
      case 15:
        return deserializeTSConditionalType(payloadPos);
      case 16:
        return deserializeTSConstructorType(payloadPos);
      case 17:
        return deserializeTSFunctionType(payloadPos);
      case 18:
        return deserializeTSImportType(payloadPos);
      case 19:
        return deserializeTSIndexedAccessType(payloadPos);
      case 20:
        return deserializeTSInferType(payloadPos);
      case 21:
        return deserializeTSIntersectionType(payloadPos);
      case 22:
        return deserializeTSLiteralType(payloadPos);
      case 23:
        return deserializeTSMappedType(payloadPos);
      case 24:
        return deserializeTSNamedTupleMember(payloadPos);
      case 26:
        return deserializeTSTemplateLiteralType(payloadPos);
      case 27:
        return deserializeTSTupleType(payloadPos);
      case 28:
        return deserializeTSTypeLiteral(payloadPos);
      case 29:
        return deserializeTSTypeOperator(payloadPos);
      case 30:
        return deserializeTSTypePredicate(payloadPos);
      case 31:
        return deserializeTSTypeQuery(payloadPos);
      case 32:
        return deserializeTSTypeReference(payloadPos);
      case 33:
        return deserializeTSUnionType(payloadPos);
      case 34:
        return deserializeTSParenthesizedType(payloadPos);
      case 35:
        return deserializeJSDocNullableType(payloadPos);
      case 36:
        return deserializeJSDocNonNullableType(payloadPos);
      case 37:
        return deserializeJSDocUnknownType(payloadPos);
      case 64:
        return deserializeTSOptionalType(payloadPos);
      case 65:
        return deserializeTSRestType(payloadPos);
      default:
        return null;
    }
  },
  deserializeTSAnyKeyword = (pos) => {
    let start;
    return {
      type: "TSAnyKeyword",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeTSStringKeyword = (pos) => {
    let start;
    return {
      type: "TSStringKeyword",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeTSBooleanKeyword = (pos) => {
    let start;
    return {
      type: "TSBooleanKeyword",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeTSNumberKeyword = (pos) => {
    let start;
    return {
      type: "TSNumberKeyword",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeTSNeverKeyword = (pos) => {
    let start;
    return {
      type: "TSNeverKeyword",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeTSIntrinsicKeyword = (pos) => {
    let start;
    return {
      type: "TSIntrinsicKeyword",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeTSUnknownKeyword = (pos) => {
    let start;
    return {
      type: "TSUnknownKeyword",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeTSNullKeyword = (pos) => {
    let start;
    return {
      type: "TSNullKeyword",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeTSUndefinedKeyword = (pos) => {
    let start;
    return {
      type: "TSUndefinedKeyword",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeTSVoidKeyword = (pos) => {
    let start;
    return {
      type: "TSVoidKeyword",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeTSSymbolKeyword = (pos) => {
    let start;
    return {
      type: "TSSymbolKeyword",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeTSThisType = (pos) => {
    let start;
    return {
      type: "TSThisType",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeTSObjectKeyword = (pos) => {
    let start;
    return {
      type: "TSObjectKeyword",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeTSBigIntKeyword = (pos) => {
    let start;
    return {
      type: "TSBigIntKeyword",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeTSTypeReference = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSTypeReference",
      typeName: null,
      typeArguments: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.typeName = deserializeTSTypeName(pos + 16);
    start.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeTSTypeName = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeIdentifierReference(payloadPos);
      case 1:
        return deserializeTSQualifiedName(payloadPos);
      case 2:
        return deserializeThisExpression(payloadPos);
      default:
        return null;
    }
  },
  deserializeTSQualifiedName = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSQualifiedName",
      left: null,
      right: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.left = deserializeTSTypeName(pos + 16);
    start.right = deserializeIdentifierName(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeTSTypeParameterInstantiation = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSTypeParameterInstantiation",
      params: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.params = deserializeVecTSType(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSTypeParameter = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSTypeParameter",
      name: null,
      constraint: null,
      default: null,
      in: uint8[pos + 12] === 1,
      out: uint8[pos + 13] === 1,
      const: uint8[pos + 14] === 1,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.name = deserializeBindingIdentifier(pos + 16);
    start.constraint = deserializeOptionTSType(pos + 48);
    start.default = deserializeOptionTSType(pos + 64);
    parent = previousParent;
    return start;
  },
  deserializeTSTypeParameterDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSTypeParameterDeclaration",
      params: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.params = deserializeVecTSTypeParameter(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSTypeAliasDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSTypeAliasDeclaration",
      id: null,
      typeParameters: null,
      typeAnnotation: null,
      declare: uint8[pos + 72] === 1,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.id = deserializeBindingIdentifier(pos + 16);
    start.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 48);
    start.typeAnnotation = deserializeTSType(pos + 56);
    parent = previousParent;
    return start;
  },
  deserializeTSAccessibility = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "private";
      case 1:
        return "protected";
      case 2:
        return "public";
      default:
        return null;
    }
  },
  deserializeTSClassImplements = (pos) => {
    let _0,
      _1,
      previousParent = parent;
    _0 = parent = {
      type: "TSClassImplements",
      expression: null,
      typeArguments: null,
      start: (_0 = int32[pos >> 2]),
      end: (_1 = int32[(pos >> 2) + 1]),
      range: [_0, _1],
      parent,
    };
    _1 = deserializeTSTypeName(pos + 16);
    if (_1.type === "TSQualifiedName") {
      let object = _1.left,
        { right } = _1,
        start,
        end,
        previous = (_1 = {
          type: "MemberExpression",
          object,
          property: right,
          optional: false,
          computed: false,
          start: (start = _1.start),
          end: (end = _1.end),
          range: [start, end],
          parent,
        });
      right.parent = previous;
      for (;;) {
        if (object.type !== "TSQualifiedName") {
          object.parent = previous;
          break;
        }
        let { left, right } = object;
        previous = previous.object = {
          type: "MemberExpression",
          object: left,
          property: right,
          optional: false,
          computed: false,
          start: (start = object.start),
          end: (end = object.end),
          range: [start, end],
          parent: previous,
        };
        right.parent = previous;
        object = left;
      }
    }
    _0.expression = _1;
    _0.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    parent = previousParent;
    return _0;
  },
  deserializeTSInterfaceDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSInterfaceDeclaration",
      id: null,
      typeParameters: null,
      extends: null,
      body: null,
      declare: uint8[pos + 88] === 1,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.id = deserializeBindingIdentifier(pos + 16);
    start.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 48);
    start.extends = deserializeVecTSInterfaceHeritage(pos + 56);
    start.body = deserializeTSInterfaceBody(int32[(pos >> 2) + 20]);
    parent = previousParent;
    return start;
  },
  deserializeTSInterfaceBody = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSInterfaceBody",
      body: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.body = deserializeVecTSSignature(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSPropertySignature = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSPropertySignature",
      computed: uint8[pos + 16] < 64,
      optional: uint8[pos + 12] === 1,
      readonly: uint8[pos + 13] === 1,
      key: null,
      typeAnnotation: null,
      accessibility: null,
      static: false,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.key = deserializePropertyKey(pos + 16);
    start.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeTSSignature = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeTSIndexSignature(payloadPos);
      case 1:
        return deserializeTSPropertySignature(payloadPos);
      case 2:
        return deserializeTSCallSignatureDeclaration(payloadPos);
      case 3:
        return deserializeTSConstructSignatureDeclaration(payloadPos);
      case 4:
        return deserializeTSMethodSignature(payloadPos);
      default:
        return null;
    }
  },
  deserializeTSIndexSignature = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSIndexSignature",
      parameters: null,
      typeAnnotation: null,
      readonly: uint8[pos + 12] === 1,
      static: uint8[pos + 13] === 1,
      accessibility: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.parameters = [deserializeTSIndexSignatureName(pos + 16)];
    start.typeAnnotation = deserializeTSTypeAnnotation(int32[(pos >> 2) + 14]);
    parent = previousParent;
    return start;
  },
  deserializeTSCallSignatureDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSCallSignatureDeclaration",
      typeParameters: null,
      params: null,
      returnType: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    end = deserializeFormalParameters(int32[(pos >> 2) + 8]);
    let thisParam = deserializeOptionBoxTSThisParameter(pos + 24);
    thisParam !== null && end.unshift(thisParam);
    start.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    start.params = end;
    start.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 40);
    parent = previousParent;
    return start;
  },
  deserializeTSMethodSignatureKind = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "method";
      case 1:
        return "get";
      case 2:
        return "set";
      default:
        return null;
    }
  },
  deserializeTSMethodSignature = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSMethodSignature",
      key: null,
      computed: uint8[pos + 16] < 64,
      optional: uint8[pos + 64] === 1,
      kind: deserializeTSMethodSignatureKind(pos + 65),
      typeParameters: null,
      params: null,
      returnType: null,
      accessibility: null,
      readonly: false,
      static: false,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    end = deserializeFormalParameters(int32[(pos >> 2) + 12]);
    let thisParam = deserializeOptionBoxTSThisParameter(pos + 40);
    thisParam !== null && end.unshift(thisParam);
    start.key = deserializePropertyKey(pos + 16);
    start.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 32);
    start.params = end;
    start.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 56);
    parent = previousParent;
    return start;
  },
  deserializeTSConstructSignatureDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSConstructSignatureDeclaration",
      typeParameters: null,
      params: null,
      returnType: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    start.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
    start.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeTSIndexSignatureName = (pos) => {
    let start, end;
    start = int32[(pos >> 2) + 4];
    end = int32[(pos >> 2) + 6];
    let previousParent = parent;
    start = parent = {
      type: "Identifier",
      decorators: [],
      name:
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, end)
          : deserializeStrSlow(start, end),
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.typeAnnotation = deserializeTSTypeAnnotation(int32[(pos >> 2) + 8]);
    parent = previousParent;
    return start;
  },
  deserializeTSInterfaceHeritage = (pos) => {
    let _2,
      _3,
      previousParent = parent;
    _2 = parent = {
      type: "TSInterfaceHeritage",
      expression: null,
      typeArguments: null,
      start: (_2 = int32[pos >> 2]),
      end: (_3 = int32[(pos >> 2) + 1]),
      range: [_2, _3],
      parent,
    };
    _3 = deserializeTSTypeName(pos + 16);
    if (_3.type === "TSQualifiedName") {
      let object = _3.left,
        { right } = _3,
        start,
        end,
        previous = (_3 = {
          type: "MemberExpression",
          object,
          property: right,
          optional: false,
          computed: false,
          start: (start = _3.start),
          end: (end = _3.end),
          range: [start, end],
          parent,
        });
      right.parent = previous;
      for (;;) {
        if (object.type !== "TSQualifiedName") {
          object.parent = previous;
          break;
        }
        let { left, right } = object;
        previous = previous.object = {
          type: "MemberExpression",
          object: left,
          property: right,
          optional: false,
          computed: false,
          start: (start = object.start),
          end: (end = object.end),
          range: [start, end],
          parent: previous,
        };
        right.parent = previous;
        object = left;
      }
    }
    _2.expression = _3;
    _2.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    parent = previousParent;
    return _2;
  },
  deserializeTSTypePredicate = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSTypePredicate",
      parameterName: null,
      asserts: uint8[pos + 12] === 1,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.parameterName = deserializeTSTypePredicateName(pos + 16);
    start.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeTSTypePredicateName = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeIdentifierName(payloadPos);
      case 1:
        return deserializeTSThisType(payloadPos);
      default:
        return null;
    }
  },
  deserializeTSExternalModuleDeclaration = (pos) => {
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      declare = uint8[pos + 80] === 1,
      previousParent = parent,
      withClause = deserializeOptionBoxWithClause(pos + 64),
      body = deserializeOptionBoxTSModuleBlock(pos + 72);
    start = parent = {
      type: "TSModuleDeclaration",
      id: null,
      ...(withClause !== null && { attributes: withClause.attributes }),
      ...(body !== null && { body }),
      kind: "module",
      declare,
      global: false,
      start,
      end,
      range: [start, end],
      parent,
    };
    start.id = deserializeStringLiteral(pos + 16);
    if (withClause !== null) for (let attribute of withClause.attributes) attribute.parent = start;
    body !== null && (body.parent = start);
    parent = previousParent;
    return start;
  },
  deserializeTSNamespaceDeclaration = (pos) => {
    let kind = deserializeTSNamespaceDeclarationKind(pos + 64),
      _4 = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      declare = uint8[pos + 65] === 1,
      previousParent = parent,
      body = deserializeTSNamespaceDeclarationBody(pos + 48);
    kind = parent = {
      type: "TSModuleDeclaration",
      id: null,
      body,
      kind,
      declare,
      global: false,
      start: _4,
      end,
      range: [_4, end],
      parent,
    };
    pos = deserializeBindingIdentifier(pos + 16);
    if (body.type === "TSModuleBlock") {
      kind.id = pos;
      body.parent = kind;
    } else {
      _4 = body.id;
      if (_4.type === "Identifier") {
        end =
          kind.id =
          parent =
            {
              type: "TSQualifiedName",
              left: pos,
              right: _4,
              start: (end = pos.start),
              end: (declare = _4.end),
              range: [end, declare],
              parent: kind,
            };
        pos.parent = _4.parent = end;
      } else {
        // Replace `left` of innermost `TSQualifiedName` with a nested `TSQualifiedName` with
        // `id` of this namespace on left, and previous `left` on right.
        kind.id = _4;
        _4.parent = kind;
        let { start } = pos;
        for (;;) {
          _4.start = _4.range[0] = start;
          if (_4.left.type === "Identifier") break;
          _4 = _4.left;
        }
        end = _4.left;
        pos.parent =
          end.parent =
          _4.left =
            {
              type: "TSQualifiedName",
              left: pos,
              right: end,
              start,
              end: (pos = end.end),
              range: [start, pos],
              parent: _4,
            };
      }
      body = body.body;
      kind.body = body;
      body.parent = kind;
    }
    parent = previousParent;
    return kind;
  },
  deserializeTSNamespaceDeclarationKind = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "module";
      case 1:
        return "namespace";
      default:
        return null;
    }
  },
  deserializeTSNamespaceDeclarationBody = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeTSNamespaceDeclaration(payloadPos);
      case 1:
        return deserializeTSModuleBlock(payloadPos);
      default:
        return null;
    }
  },
  deserializeTSGlobalDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent,
      keywordEnd;
    start = parent = {
      type: "TSModuleDeclaration",
      id: null,
      body: null,
      kind: "global",
      declare: uint8[pos + 88] === 1,
      global: true,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.id = {
      type: "Identifier",
      decorators: [],
      name: "global",
      optional: false,
      typeAnnotation: null,
      start: (end = int32[(pos >> 2) + 4]),
      end: (keywordEnd = int32[(pos >> 2) + 5]),
      range: [end, keywordEnd],
      parent,
    };
    start.body = deserializeTSModuleBlock(pos + 24);
    parent = previousParent;
    return start;
  },
  deserializeTSModuleBlock = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSModuleBlock",
      body: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.body =
      int32[(pos >> 2) + 6] === 0
        ? deserializeVecStatement(pos + 40)
        : deserializeVecStatement(pos + 40, deserializeVecDirective(pos + 16));
    parent = previousParent;
    return start;
  },
  deserializeTSTypeLiteral = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSTypeLiteral",
      members: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.members = deserializeVecTSSignature(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSInferType = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSInferType",
      typeParameter: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.typeParameter = deserializeTSTypeParameter(int32[(pos >> 2) + 4]);
    parent = previousParent;
    return start;
  },
  deserializeTSTypeQuery = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSTypeQuery",
      exprName: null,
      typeArguments: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.exprName = deserializeTSTypeQueryExprName(pos + 16);
    start.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeTSTypeQueryExprName = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeIdentifierReference(payloadPos);
      case 1:
        return deserializeTSQualifiedName(payloadPos);
      case 2:
        return deserializeThisExpression(payloadPos);
      case 3:
        return deserializeTSImportType(payloadPos);
      default:
        return null;
    }
  },
  deserializeTSImportType = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSImportType",
      source: null,
      options: null,
      qualifier: null,
      typeArguments: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.source = deserializeStringLiteral(pos + 16);
    start.options = deserializeOptionBoxObjectExpression(pos + 64);
    start.qualifier = deserializeOptionTSImportTypeQualifier(pos + 72);
    start.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 88);
    parent = previousParent;
    return start;
  },
  deserializeTSImportTypeQualifier = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeIdentifierName(payloadPos);
      case 1:
        return deserializeTSImportTypeQualifiedName(payloadPos);
      default:
        return null;
    }
  },
  deserializeTSImportTypeQualifiedName = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSQualifiedName",
      left: null,
      right: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.left = deserializeTSImportTypeQualifier(pos + 16);
    start.right = deserializeIdentifierName(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeTSFunctionType = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSFunctionType",
      typeParameters: null,
      params: null,
      returnType: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    end = deserializeFormalParameters(int32[(pos >> 2) + 8]);
    let thisParam = deserializeOptionBoxTSThisParameter(pos + 24);
    thisParam !== null && end.unshift(thisParam);
    start.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    start.params = end;
    start.returnType = deserializeTSTypeAnnotation(int32[(pos >> 2) + 10]);
    parent = previousParent;
    return start;
  },
  deserializeTSConstructorType = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSConstructorType",
      abstract: uint8[pos + 40] === 1,
      typeParameters: null,
      params: null,
      returnType: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    start.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
    start.returnType = deserializeTSTypeAnnotation(int32[(pos >> 2) + 8]);
    parent = previousParent;
    return start;
  },
  deserializeTSMappedType = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSMappedType",
      key: null,
      constraint: null,
      nameType: null,
      typeAnnotation: null,
      optional: null,
      readonly: deserializeOptionTSMappedTypeModifierOperator(pos + 97),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    end = deserializeOptionTSMappedTypeModifierOperator(pos + 96);
    end === null && (end = false);
    start.key = deserializeBindingIdentifier(pos + 16);
    start.constraint = deserializeTSType(pos + 48);
    start.nameType = deserializeOptionTSType(pos + 64);
    start.typeAnnotation = deserializeOptionTSType(pos + 80);
    start.optional = end;
    parent = previousParent;
    return start;
  },
  deserializeTSMappedTypeModifierOperator = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return true;
      case 1:
        return "+";
      case 2:
        return "-";
      default:
        return null;
    }
  },
  deserializeTSTemplateLiteralType = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSTemplateLiteralType",
      quasis: null,
      types: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.quasis = deserializeVecTemplateElement(pos + 16);
    start.types = deserializeVecTSType(pos + 40);
    parent = previousParent;
    return start;
  },
  deserializeTSAsExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSAsExpression",
      expression: null,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.expression = deserializeExpression(pos + 16);
    start.typeAnnotation = deserializeTSType(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeTSSatisfiesExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSSatisfiesExpression",
      expression: null,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.expression = deserializeExpression(pos + 16);
    start.typeAnnotation = deserializeTSType(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeTSTypeAssertion = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSTypeAssertion",
      typeAnnotation: null,
      expression: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.typeAnnotation = deserializeTSType(pos + 16);
    start.expression = deserializeExpression(pos + 32);
    parent = previousParent;
    return start;
  },
  deserializeTSImportEqualsDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSImportEqualsDeclaration",
      id: null,
      moduleReference: null,
      importKind: deserializeImportOrExportKind(pos + 12),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.id = deserializeBindingIdentifier(pos + 16);
    start.moduleReference = deserializeTSModuleReference(pos + 48);
    parent = previousParent;
    return start;
  },
  deserializeTSModuleReference = (pos) => {
    let payloadPos = int32[(pos >> 2) + 2];
    switch (uint8[pos]) {
      case 0:
        return deserializeTSExternalModuleReference(payloadPos);
      case 1:
        return deserializeIdentifierReference(payloadPos);
      case 2:
        return deserializeTSQualifiedName(payloadPos);
      default:
        return null;
    }
  },
  deserializeTSExternalModuleReference = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSExternalModuleReference",
      expression: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.expression = deserializeStringLiteral(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSNonNullExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSNonNullExpression",
      expression: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeDecorator = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "Decorator",
      expression: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSExportAssignment = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSExportAssignment",
      expression: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSNamespaceExportDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSNamespaceExportDeclaration",
      id: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.id = deserializeIdentifierName(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeTSInstantiationExpression = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSInstantiationExpression",
      expression: null,
      typeArguments: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.expression = deserializeExpression(pos + 16);
    start.typeArguments = deserializeTSTypeParameterInstantiation(int32[(pos >> 2) + 8]);
    parent = previousParent;
    return start;
  },
  deserializeImportOrExportKind = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "value";
      case 1:
        return "type";
      default:
        return null;
    }
  },
  deserializeJSDocNullableType = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSJSDocNullableType",
      typeAnnotation: null,
      postfix: uint8[pos + 12] === 1,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeJSDocNonNullableType = (pos) => {
    let start,
      end,
      previousParent = parent;
    start = parent = {
      type: "TSJSDocNonNullableType",
      typeAnnotation: null,
      postfix: uint8[pos + 12] === 1,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
    start.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return start;
  },
  deserializeJSDocUnknownType = (pos) => {
    let start;
    return {
      type: "TSJSDocUnknownType",
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
      parent,
    };
  },
  deserializeCommentKind = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "Line";
      case 1:
      case 2:
        return "Block";
      case 3:
      case 4:
        return "Line";
      default:
        return null;
    }
  },
  deserializeComment = (pos) => {
    let type = deserializeCommentKind(pos + 17),
      start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1];
    pos = uint8[pos + 17];
    return {
      type,
      value: sourceText.slice(start + (pos < 3 ? 2 : pos), end - (type === "Line" ? 0 : 2)),
      start,
      end,
      range: [start, end],
    };
  },
  deserializeModuleKind = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "script";
      case 1:
        return "module";
      case 3:
        return "commonjs";
      default:
        return null;
    }
  },
  deserializeSpan = (pos) => ({
    start: int32[pos >> 2],
    end: int32[(pos >> 2) + 1],
  }),
  deserializeNameSpan = (pos) => {
    let start;
    start = int32[(pos >> 2) + 2];
    let valueStrLen = int32[(pos >> 2) + 4];
    return {
      value:
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, valueStrLen)
          : deserializeStrSlow(start, valueStrLen),
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
    };
  },
  deserializeImportEntry = (pos) => ({
    importName: deserializeImportImportName(pos + 32),
    localName: deserializeNameSpan(pos + 64),
    isType: uint8[pos + 88] === 1,
  }),
  deserializeImportImportName = (pos) => {
    switch (uint8[pos]) {
      case 0:
        pos = deserializeNameSpan(pos + 8);
        return {
          kind: "Name",
          name: pos.value,
          start: pos.start,
          end: pos.end,
          range: pos.range,
        };
      case 1:
        return {
          kind: "NamespaceObject",
          name: null,
          start: null,
          end: null,
          range: [null, null],
        };
      case 2:
        var { start, end } = deserializeSpan(pos + 8);
        return {
          kind: "Default",
          name: null,
          start,
          end,
          range: [start, end],
        };
      case 3:
        var { start, end } = deserializeSpan(pos + 8);
        return {
          kind: "Source",
          name: null,
          start,
          end,
          range: [start, end],
        };
      default:
        return null;
    }
  },
  deserializeExportEntry = (pos) => {
    let start;
    return {
      moduleRequest: deserializeOptionNameSpan(pos + 16),
      importName: deserializeExportImportName(pos + 40),
      exportName: deserializeExportExportName(pos + 72),
      localName: deserializeExportLocalName(pos + 104),
      isType: uint8[pos + 136] === 1,
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
    };
  },
  deserializeExportImportName = (pos) => {
    switch (uint8[pos]) {
      case 0:
        pos = deserializeNameSpan(pos + 8);
        return {
          kind: "Name",
          name: pos.value,
          start: pos.start,
          end: pos.end,
          range: pos.range,
        };
      case 1:
        return {
          kind: "All",
          name: null,
          start: null,
          end: null,
          range: [null, null],
        };
      case 2:
        return {
          kind: "AllButDefault",
          name: null,
          start: null,
          end: null,
          range: [null, null],
        };
      case 3:
        return {
          kind: "None",
          name: null,
          start: null,
          end: null,
          range: [null, null],
        };
      case 4:
        var { start, end } = deserializeSpan(pos + 8);
        return {
          kind: "Source",
          name: null,
          start,
          end,
          range: [start, end],
        };
      default:
        return null;
    }
  },
  deserializeExportExportName = (pos) => {
    switch (uint8[pos]) {
      case 0:
        pos = deserializeNameSpan(pos + 8);
        return {
          kind: "Name",
          name: pos.value,
          start: pos.start,
          end: pos.end,
          range: pos.range,
        };
      case 1:
        var { start, end } = deserializeSpan(pos + 8);
        return {
          kind: "Default",
          name: null,
          start,
          end,
          range: [start, end],
        };
      case 2:
        return {
          kind: "None",
          name: null,
          start: null,
          end: null,
          range: [null, null],
        };
      default:
        return null;
    }
  },
  deserializeExportLocalName = (pos) => {
    switch (uint8[pos]) {
      case 0:
        var nameSpan = deserializeNameSpan(pos + 8);
        return {
          kind: "Name",
          name: nameSpan.value,
          start: nameSpan.start,
          end: nameSpan.end,
          range: nameSpan.range,
        };
      case 1:
        var nameSpan = deserializeNameSpan(pos + 8);
        return {
          kind: "Default",
          name: nameSpan.value,
          start: nameSpan.start,
          end: nameSpan.end,
          range: nameSpan.range,
        };
      case 2:
        return {
          kind: "None",
          name: null,
          start: null,
          end: null,
          range: [null, null],
        };
      default:
        return null;
    }
  },
  deserializeDynamicImport = (pos) => {
    let start;
    return {
      moduleRequest: deserializeSpan(pos + 8),
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
    };
  },
  deserializeAssignmentOperator = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "=";
      case 1:
        return "+=";
      case 2:
        return "-=";
      case 3:
        return "*=";
      case 4:
        return "/=";
      case 5:
        return "%=";
      case 6:
        return "**=";
      case 7:
        return "<<=";
      case 8:
        return ">>=";
      case 9:
        return ">>>=";
      case 10:
        return "|=";
      case 11:
        return "^=";
      case 12:
        return "&=";
      case 13:
        return "||=";
      case 14:
        return "&&=";
      case 15:
        return "??=";
      default:
        return null;
    }
  },
  deserializeBinaryOperator = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "==";
      case 1:
        return "!=";
      case 2:
        return "===";
      case 3:
        return "!==";
      case 4:
        return "<";
      case 5:
        return "<=";
      case 6:
        return ">";
      case 7:
        return ">=";
      case 8:
        return "+";
      case 9:
        return "-";
      case 10:
        return "*";
      case 11:
        return "/";
      case 12:
        return "%";
      case 13:
        return "**";
      case 14:
        return "<<";
      case 15:
        return ">>";
      case 16:
        return ">>>";
      case 17:
        return "|";
      case 18:
        return "^";
      case 19:
        return "&";
      case 20:
        return "in";
      case 21:
        return "instanceof";
      default:
        return null;
    }
  },
  deserializeLogicalOperator = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "||";
      case 1:
        return "&&";
      case 2:
        return "??";
      default:
        return null;
    }
  },
  deserializeUnaryOperator = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "+";
      case 1:
        return "-";
      case 2:
        return "!";
      case 3:
        return "~";
      case 4:
        return "typeof";
      case 5:
        return "void";
      case 6:
        return "delete";
      default:
        return null;
    }
  },
  deserializeUpdateOperator = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "++";
      case 1:
        return "--";
      default:
        return null;
    }
  },
  deserializeRawTransferData = (pos) => ({
    program: deserializeProgram(pos),
    comments: deserializeVecComment(pos + 152),
    module: deserializeEcmaScriptModule(pos + 176),
    errors: deserializeVecError(pos + 280),
  }),
  deserializeError = (pos) => {
    let messageStrPos = int32[pos >> 2],
      messageStrLen = int32[(pos >> 2) + 2],
      codeframeStrPos = int32[(pos >> 2) + 14],
      codeframeStrLen = int32[(pos >> 2) + 16];
    return {
      severity: deserializeErrorSeverity(pos + 80),
      message:
        messageStrPos >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(messageStrPos - sourceStartPos, messageStrLen)
          : deserializeStrSlow(messageStrPos, messageStrLen),
      labels: deserializeVecErrorLabel(pos + 16),
      helpMessage: deserializeOptionStr(pos + 40),
      codeframe:
        codeframeStrPos >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(codeframeStrPos - sourceStartPos, codeframeStrLen)
          : deserializeStrSlow(codeframeStrPos, codeframeStrLen),
      code: deserializeOptionBoxErrorCode(pos + 72),
    };
  },
  deserializeErrorCode = (pos) => ({
    scope: deserializeOptionStr(pos),
    name: deserializeOptionStr(pos + 16),
  }),
  deserializeErrorSeverity = (pos) => {
    switch (uint8[pos]) {
      case 0:
        return "Error";
      case 1:
        return "Warning";
      case 2:
        return "Advice";
      default:
        return null;
    }
  },
  deserializeErrorLabel = (pos) => {
    let start;
    return {
      message: deserializeOptionStr(pos + 8),
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
    };
  },
  deserializeEcmaScriptModule = (pos) => ({
    hasModuleSyntax: uint8[pos + 96] === 1,
    staticImports: deserializeVecStaticImport(pos),
    staticExports: deserializeVecStaticExport(pos + 24),
    dynamicImports: deserializeVecDynamicImport(pos + 48),
    importMetas: deserializeVecSpan(pos + 72),
  }),
  deserializeStaticImport = (pos) => {
    let start;
    return {
      moduleRequest: deserializeNameSpan(pos + 8),
      entries: deserializeVecImportEntry(pos + 32),
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
    };
  },
  deserializeStaticExport = (pos) => {
    let start;
    return {
      entries: deserializeVecExportEntry(pos + 8),
      start: (start = int32[pos >> 2]),
      end: (pos = int32[(pos >> 2) + 1]),
      range: [start, pos],
    };
  };

function deserializeStrSlow(pos, len) {
  let pos32,
    _5,
    end = pos + len,
    // String which is within source text and ends at or before first non-ASCII character in source text
    // is all ASCII. So slice it from `sourceTextLatin`.
    //
    // Note: Tried reducing this check to a single branch by making the comparison the equivalent of this Rust:
    // `end.wrapping_sub(sourceStartPos) <= firstNonAsciiOffset`.
    //
    // The JS versions tried were:
    // - `((end - sourceStartPos) >>> 0) <= firstNonAsciiOffset`
    // - `((end - sourceStartPos) & 0x7FFF_FFFF) <= firstNonAsciiOffset`
    // But it turned out that these are both slower by 5-10% on files which are all ASCII.
    //
    // `>>>` is slower as V8 can't assume result fits in an SMI (which is a 32-bit *signed* integer),
    // as result could be greater or equal to `2 ** 31`. So it converts both the comparison's operands to `float64`s
    // and does float compare (which is slower than integer compare).
    //
    // `& 0x7FFF_FFFF` is slower as it has a longer chain of data dependencies than the 2 independent
    // branch comparisons.
    //
    // Both branches are very predictable, so 2 branches wins.
    isInSourceRegion = pos >= sourceStartPos;
  if (isInSourceRegion && end <= firstNonAsciiPos)
    return sourceTextLatin.substr(pos - sourceStartPos, len);
  if (len === 0) return "";
  // Use `utf8Slice` for strings longer than 64 bytes
  if (len > 64) return utf8Slice.call(uint8, pos, end);
  // If string is in source region, use slice of `sourceTextLatin` if all ASCII
  if (isInSourceRegion) {
    isInSourceRegion = (end + 3) >> 2;
    pos32 = pos >> 2;
    _5 = 0;
    do _5 |= int32[pos32] | int32[pos32 + 1] | int32[pos32 + 2] | int32[pos32 + 3];
    while ((pos32 += 4) < isInSourceRegion);
    if (_5 & 0x80808080) return utf8Slice.call(uint8, pos, end);
    // String is all ASCII, so slice from `sourceTextLatin`
    return sourceTextLatin.substr(pos - sourceStartPos, len);
  }
  isInSourceRegion = stringDecodeArrays[len];
  pos32 = 0;
  _5 = 0;
  do _5 |= isInSourceRegion[pos32] = uint8[pos + pos32];
  while (++pos32 < len);
  if (_5 >= 128) return utf8Slice.call(uint8, pos, end);
  // Call `fromCharCode` with temp array
  return fromCharCode.apply(null, isInSourceRegion);
}

const deserializeStr = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    pos = int32[pos];
    // String which starts at or after end of last non-ASCII character in source text
    // is within source text, and all ASCII. So slice it from `sourceTextLatin`.
    if (pos >= lastNonAsciiCharEndPos) return sourceTextLatin.substr(pos - sourceStartPos, len);
    return deserializeStrSlow(pos, len);
  },
  deserializeVecComment = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeComment(pos);
      pos += 24;
    }
    return arr;
  },
  deserializeOptionHashbang = (pos) =>
    int32[(pos >> 2) + 4] === 0 ? null : deserializeHashbang(pos),
  deserializeVecDirective = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeDirective(pos);
      pos += 80;
    }
    return arr;
  },
  deserializeVecStatement = (pos, arr) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return arr === void 0 ? [] : arr;
    pos = int32[pos];
    let i = 0;
    if (arr === void 0 || arr.length === 0) arr = Array(len);
    else {
      i = arr.length;
      arr.length = i + len;
    }
    len = i + len;
    for (; i < len; i++) {
      arr[i] = deserializeStatement(pos);
      pos += 16;
    }
    return arr;
  },
  deserializeVecArrayExpressionElement = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeArrayExpressionElement(pos);
      pos += 16;
    }
    return arr;
  },
  deserializeVecObjectPropertyKind = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeObjectPropertyKind(pos);
      pos += 16;
    }
    return arr;
  },
  deserializeVecTemplateElement = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeTemplateElement(pos);
      pos += 48;
    }
    return arr;
  },
  deserializeVecExpression = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeExpression(pos);
      pos += 16;
    }
    return arr;
  },
  deserializeOptionBoxTSTypeParameterInstantiation = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeTSTypeParameterInstantiation(int32[pos >> 2]);

function deserializeJSStrSlow(pos, strPos, strLen) {
  let first;
  if (uint8[pos + 12] === 0) return deserializeStrSlow(strPos, strLen);
  strPos = uint8;
  pos >>= 2;
  strLen = int32[pos + 2];
  pos = int32[pos];
  strLen = pos + strLen;
  let out = "";
  for (; pos < strLen;) {
    first = strPos[pos++];
    first =
      first < 128
        ? first
        : first < 224
          ? ((first & 31) << 6) | (strPos[pos++] & 63)
          : first < 240
            ? ((first & 15) << 12) | ((strPos[pos++] & 63) << 6) | (strPos[pos++] & 63)
            : ((first & 7) << 18)
              | ((strPos[pos++] & 63) << 12)
              | ((strPos[pos++] & 63) << 6)
              | (strPos[pos++] & 63);
    // Unlike UTF-8 decoders, `fromCodePoint` preserves surrogate code points
    out += String.fromCodePoint(first);
  }
  return out;
}

const deserializeJSStr = (pos) => {
    let pos32 = pos >> 2,
      strPos = int32[pos32];
    pos32 = int32[pos32 + 2];
    // String which starts at or after end of last non-ASCII character in source text
    // is within source text, and all ASCII. So slice it from `sourceTextLatin`.
    if (strPos >= lastNonAsciiCharEndPos)
      return sourceTextLatin.substr(strPos - sourceStartPos, pos32);
    return deserializeJSStrSlow(pos, strPos, pos32);
  },
  deserializeOptionJSStr = (pos) => (int32[pos >> 2] === 0 ? null : deserializeJSStr(pos)),
  deserializeVecArgument = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeArgument(pos);
      pos += 16;
    }
    return arr;
  },
  deserializeVecArrayAssignmentTargetElement = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeArrayAssignmentTargetElement(pos);
      pos += 16;
    }
    return arr;
  },
  deserializeOptionBoxAssignmentTargetRest = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeAssignmentTargetRest(int32[pos >> 2]),
  deserializeVecAssignmentTargetProperty = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeAssignmentTargetProperty(pos);
      pos += 16;
    }
    return arr;
  },
  deserializeOptionExpression = (pos) => (uint8[pos] === 255 ? null : deserializeExpression(pos)),
  deserializeVecVariableDeclarator = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeVariableDeclarator(pos);
      pos += 56;
    }
    return arr;
  },
  deserializeOptionBoxTSTypeAnnotation = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeTSTypeAnnotation(int32[pos >> 2]),
  deserializeOptionStatement = (pos) => (uint8[pos] === 255 ? null : deserializeStatement(pos)),
  deserializeOptionForStatementInit = (pos) =>
    uint8[pos] === 255 ? null : deserializeForStatementInit(pos),
  deserializeOptionLabelIdentifier = (pos) =>
    int32[(pos >> 2) + 4] === 0 ? null : deserializeLabelIdentifier(pos),
  deserializeVecSwitchCase = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeSwitchCase(pos);
      pos += 56;
    }
    return arr;
  },
  deserializeOptionBoxCatchClause = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeCatchClause(int32[pos >> 2]),
  deserializeOptionBoxBlockStatement = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeBlockStatement(int32[pos >> 2]),
  deserializeOptionCatchParameter = (pos) =>
    uint8[pos + 16] === 255 ? null : deserializeCatchParameter(pos),
  deserializeVecBindingProperty = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeBindingProperty(pos);
      pos += 48;
    }
    return arr;
  },
  deserializeOptionBoxBindingRestElement = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeBindingRestElement(int32[pos >> 2]),
  deserializeVecArrayPatternElement = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeArrayPatternElement(pos);
      pos += 16;
    }
    return arr;
  },
  deserializeOptionBindingIdentifier = (pos) =>
    int32[(pos >> 2) + 4] === 0 ? null : deserializeBindingIdentifier(pos),
  deserializeOptionBoxTSTypeParameterDeclaration = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeTSTypeParameterDeclaration(int32[pos >> 2]),
  deserializeOptionBoxTSThisParameter = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeTSThisParameter(int32[pos >> 2]),
  deserializeOptionBoxFunctionBody = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeFunctionBody(int32[pos >> 2]),
  deserializeVecFormalParameter = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeFormalParameter(pos);
      pos += 72;
    }
    return arr;
  },
  deserializeVecDecorator = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeDecorator(pos);
      pos += 32;
    }
    return arr;
  },
  deserializeOptionBoxExpression = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeExpression(int32[pos >> 2]),
  deserializeOptionTSAccessibility = (pos) =>
    uint8[pos] === 255 ? null : deserializeTSAccessibility(pos),
  deserializeVecTSClassImplements = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeTSClassImplements(pos);
      pos += 40;
    }
    return arr;
  },
  deserializeVecClassElement = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeClassElement(pos);
      pos += 16;
    }
    return arr;
  },
  deserializeOptionImportPhase = (pos) => (uint8[pos] === 2 ? null : deserializeImportPhase(pos)),
  deserializeVecImportDeclarationSpecifier = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeImportDeclarationSpecifier(pos);
      pos += 16;
    }
    return arr;
  },
  deserializeOptionVecImportDeclarationSpecifier = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeVecImportDeclarationSpecifier(pos),
  deserializeOptionBoxWithClause = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeWithClause(int32[pos >> 2]),
  deserializeVecImportAttribute = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeImportAttribute(pos);
      pos += 120;
    }
    return arr;
  },
  deserializeVecExportSpecifier = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeExportSpecifier(pos);
      pos += 128;
    }
    return arr;
  },
  deserializeOptionModuleExportName = (pos) =>
    uint8[pos] === 255 ? null : deserializeModuleExportName(pos),
  deserializeOptionStr = (pos) => (int32[pos >> 2] === 0 ? null : deserializeStr(pos)),
  deserializeVecJSXChild = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeJSXChild(pos);
      pos += 16;
    }
    return arr;
  },
  deserializeOptionBoxJSXClosingElement = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeJSXClosingElement(int32[pos >> 2]),
  deserializeVecJSXAttributeItem = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeJSXAttributeItem(pos);
      pos += 16;
    }
    return arr;
  },
  deserializeOptionJSXAttributeValue = (pos) =>
    uint8[pos] === 255 ? null : deserializeJSXAttributeValue(pos),
  deserializeVecTSEnumMember = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeTSEnumMember(pos);
      pos += 48;
    }
    return arr;
  },
  deserializeVecTSType = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeTSType(pos);
      pos += 16;
    }
    return arr;
  },
  deserializeVecTSTupleElement = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeTSTupleElement(pos);
      pos += 16;
    }
    return arr;
  },
  deserializeOptionTSType = (pos) => (uint8[pos] === 255 ? null : deserializeTSType(pos)),
  deserializeVecTSTypeParameter = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeTSTypeParameter(pos);
      pos += 80;
    }
    return arr;
  },
  deserializeVecTSInterfaceHeritage = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeTSInterfaceHeritage(pos);
      pos += 40;
    }
    return arr;
  },
  deserializeVecTSSignature = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeTSSignature(pos);
      pos += 16;
    }
    return arr;
  },
  deserializeOptionBoxTSModuleBlock = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeTSModuleBlock(int32[pos >> 2]),
  deserializeOptionBoxObjectExpression = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeObjectExpression(int32[pos >> 2]),
  deserializeOptionTSImportTypeQualifier = (pos) =>
    uint8[pos] === 2 ? null : deserializeTSImportTypeQualifier(pos),
  deserializeOptionTSMappedTypeModifierOperator = (pos) =>
    uint8[pos] === 255 ? null : deserializeTSMappedTypeModifierOperator(pos),
  deserializeOptionNameSpan = (pos) =>
    int32[(pos >> 2) + 2] === 0 ? null : deserializeNameSpan(pos),
  deserializeVecError = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeError(pos);
      pos += 88;
    }
    return arr;
  },
  deserializeVecErrorLabel = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeErrorLabel(pos);
      pos += 24;
    }
    return arr;
  },
  deserializeOptionBoxErrorCode = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeErrorCode(int32[pos >> 2]),
  deserializeVecStaticImport = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeStaticImport(pos);
      pos += 56;
    }
    return arr;
  },
  deserializeVecStaticExport = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeStaticExport(pos);
      pos += 32;
    }
    return arr;
  },
  deserializeVecDynamicImport = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeDynamicImport(pos);
      pos += 16;
    }
    return arr;
  },
  deserializeVecSpan = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeSpan(pos);
      pos += 8;
    }
    return arr;
  },
  deserializeVecImportEntry = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeImportEntry(pos);
      pos += 96;
    }
    return arr;
  },
  deserializeVecExportEntry = (pos) => {
    pos >>= 2;
    let len = int32[pos + 2];
    if (len === 0) return [];
    pos = int32[pos];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeExportEntry(pos);
      pos += 144;
    }
    return arr;
  };
