// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/raw_transfer/mod.rs`.

// Tables shared by all deserializers. Assigned to module-level `const`s, rather than read
// from `tables` each time, because functions which read a module-level `const` are
// optimized as if its value is a constant. That may not be the case for imports,
// as an import can be read before it's initialized.
import * as tables from "./tables.js";

const { ENUM_PAYLOADS, REGEXP_FLAGS, STRING_DECODE_ARRAYS } = tables,
  // State for the file being deserialized.
  //
  // These values are properties of a `const` object, not top-level `var`s or `let`s,
  // because that's faster.
  //
  // The values change for each file, so top-level variables holding them would be reassigned.
  // V8 knows nothing about the value of a top-level `var` or `let` which is reassigned,
  // so even in optimized code, a function which reads it has to load it and check its type.
  // Reading or writing a top-level `let` from within a function also requires a check that
  // it's initialized (TDZ check), which TurboFan-optimized code keeps if the `let`
  // is reassigned.
  //
  // `STATE` is `const`, so Maglev and TurboFan embed it in optimized code as a constant,
  // and know its shape. Reading a top-level `const` from within a function requires
  // a TDZ check in bytecode, but Maglev and TurboFan remove it.
  //
  // V8 also tracks what kind of value each property holds:
  // - Number properties only ever contain SMIs, so reading them requires no checks.
  // - Typed array properties always contain a typed array of the same type (empty ones
  //   from `tables` when not deserializing a file). So V8 tracks their type,
  //   and reading them requires no checks.
  // - String properties never contain SMIs, so reading them skips the SMI check
  //   (but V8 still checks that they're strings).
  STATE = {
    uint8: tables.EMPTY_UINT8_ARRAY,
    int32: tables.EMPTY_INT32_ARRAY,
    float64: tables.EMPTY_FLOAT64_ARRAY,
    sourceText: null,
    sourceTextLatin: null,
    sourceStartPos: 0,
    nonAsciiStrsEndPos: 0,
  },
  { fromCharCode } = String,
  { utf8Slice, latin1Slice } = Buffer.prototype;

export const deserialize = (buffer, sourceText, sourceStartPos, sourceByteLen) =>
    deserializeWith(buffer, sourceText, sourceStartPos, sourceByteLen, deserializeRawTransferData),
  resetBuffer = () => {
    // Clear buffer and source text strings to allow them to be garbage collected
    STATE.uint8 = tables.EMPTY_UINT8_ARRAY;
    STATE.int32 = tables.EMPTY_INT32_ARRAY;
    STATE.float64 = tables.EMPTY_FLOAT64_ARRAY;
    STATE.sourceText = STATE.sourceTextLatin = null;
  };

const deserializeWith = (buffer, sourceText, sourceStartPos, sourceByteLen, deserialize) => {
    var { uint8, int32 } = buffer;
    STATE.uint8 = uint8;
    STATE.int32 = int32;
    STATE.float64 = buffer.float64;
    STATE.sourceText = sourceText;
    STATE.sourceStartPos = sourceStartPos;
    STATE.sourceTextLatin =
      sourceText.length === sourceByteLen
        ? sourceText
        : latin1Slice.call(uint8, sourceStartPos, sourceStartPos + sourceByteLen);
    // Rust side copies strings in source text which contain non-ASCII characters
    // into a region of the arena which ends at `nonAsciiStrsEndPos`.
    // Strings which start before it are those copies, so contain non-ASCII characters.
    // If source text is all ASCII, no strings start before it.
    STATE.nonAsciiStrsEndPos = int32[536870894];
    var data = deserialize(int32[536870891]);
    resetBuffer();
    return data;
  },
  deserializeProgram = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start = int32[pos32],
      end = int32[pos32 + 1],
      program = {
        type: "Program",
        body: null,
        sourceType: ENUM_PAYLOADS[STATE.uint8[(pos + 145) | 0] + 54],
        hashbang: null,
        start,
        end,
        range: [start, end],
        parent: null,
      };
    program.hashbang = deserializeOptionHashbang((pos + 56) | 0, program);
    var body = deserializeVecDirective((pos + 88) | 0, program);
    program.body = deserializeVecStatement((pos + 112) | 0, program, body);
    return program;
  },
  deserializeExpression = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeBooleanLiteral(pos, parent);
      case 1:
        return deserializeNullLiteral(pos, parent);
      case 2:
        return deserializeNumericLiteral(pos, parent);
      case 3:
        return deserializeBigIntLiteral(pos, parent);
      case 4:
        return deserializeRegExpLiteral(pos, parent);
      case 5:
        return deserializeStringLiteral(pos, parent);
      case 6:
        return deserializeTemplateLiteral(pos, parent);
      case 7:
        return deserializeIdentifierReference(pos, parent);
      case 8:
        return deserializeSuper(pos, parent);
      case 9:
        return deserializeArrayExpression(pos, parent);
      case 10:
        return deserializeArrowFunctionExpression(pos, parent);
      case 11:
        return deserializeAssignmentExpression(pos, parent);
      case 12:
        return deserializeAwaitExpression(pos, parent);
      case 13:
        return deserializeBinaryExpression(pos, parent);
      case 14:
        return deserializeCallExpression(pos, parent);
      case 15:
        return deserializeChainExpression(pos, parent);
      case 16:
        return deserializeClass(pos, parent);
      case 17:
        return deserializeConditionalExpression(pos, parent);
      case 18:
        return deserializeFunction(pos, parent);
      case 19:
        return deserializeImportExpression(pos, parent);
      case 20:
        return deserializeLogicalExpression(pos, parent);
      case 21:
        return deserializeNewExpression(pos, parent);
      case 22:
        return deserializeObjectExpression(pos, parent);
      case 23:
        return deserializeParenthesizedExpression(pos, parent);
      case 24:
        return deserializeSequenceExpression(pos, parent);
      case 25:
        return deserializeTaggedTemplateExpression(pos, parent);
      case 26:
        return deserializeThisExpression(pos, parent);
      case 27:
        return deserializeUnaryExpression(pos, parent);
      case 28:
        return deserializeUpdateExpression(pos, parent);
      case 29:
        return deserializeYieldExpression(pos, parent);
      case 30:
        return deserializePrivateInExpression(pos, parent);
      case 31:
        return deserializeImportMeta(pos, parent);
      case 32:
        return deserializeNewTarget(pos, parent);
      case 33:
        return deserializeJSXElement(pos, parent);
      case 34:
        return deserializeJSXFragment(pos, parent);
      case 35:
        return deserializeTSAsExpression(pos, parent);
      case 36:
        return deserializeTSSatisfiesExpression(pos, parent);
      case 37:
        return deserializeTSTypeAssertion(pos, parent);
      case 38:
        return deserializeTSNonNullExpression(pos, parent);
      case 39:
        return deserializeTSInstantiationExpression(pos, parent);
      case 40:
        return deserializeV8IntrinsicExpression(pos, parent);
      case 48:
        return deserializeComputedMemberExpression(pos, parent);
      case 49:
        return deserializeStaticMemberExpression(pos, parent);
      case 50:
        return deserializePrivateFieldExpression(pos, parent);
      default:
        return null;
    }
  },
  deserializeIdentifierName = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "Identifier",
        decorators: [],
        name: null,
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.name =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    return node;
  },
  deserializeIdentifierReference = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "Identifier",
        decorators: [],
        name: null,
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.name =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    return node;
  },
  deserializeBindingIdentifier = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "Identifier",
        decorators: [],
        name: null,
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.name =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    return node;
  },
  deserializeLabelIdentifier = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "Identifier",
        decorators: [],
        name: null,
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.name =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    return node;
  },
  deserializeThisExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "ThisExpression",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeArrayExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ArrayExpression",
        elements: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.elements = deserializeVecArrayExpressionElement((pos + 16) | 0, node);
    return node;
  },
  deserializeArrayExpressionElement = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeBooleanLiteral(pos, parent);
      case 1:
        return deserializeNullLiteral(pos, parent);
      case 2:
        return deserializeNumericLiteral(pos, parent);
      case 3:
        return deserializeBigIntLiteral(pos, parent);
      case 4:
        return deserializeRegExpLiteral(pos, parent);
      case 5:
        return deserializeStringLiteral(pos, parent);
      case 6:
        return deserializeTemplateLiteral(pos, parent);
      case 7:
        return deserializeIdentifierReference(pos, parent);
      case 8:
        return deserializeSuper(pos, parent);
      case 9:
        return deserializeArrayExpression(pos, parent);
      case 10:
        return deserializeArrowFunctionExpression(pos, parent);
      case 11:
        return deserializeAssignmentExpression(pos, parent);
      case 12:
        return deserializeAwaitExpression(pos, parent);
      case 13:
        return deserializeBinaryExpression(pos, parent);
      case 14:
        return deserializeCallExpression(pos, parent);
      case 15:
        return deserializeChainExpression(pos, parent);
      case 16:
        return deserializeClass(pos, parent);
      case 17:
        return deserializeConditionalExpression(pos, parent);
      case 18:
        return deserializeFunction(pos, parent);
      case 19:
        return deserializeImportExpression(pos, parent);
      case 20:
        return deserializeLogicalExpression(pos, parent);
      case 21:
        return deserializeNewExpression(pos, parent);
      case 22:
        return deserializeObjectExpression(pos, parent);
      case 23:
        return deserializeParenthesizedExpression(pos, parent);
      case 24:
        return deserializeSequenceExpression(pos, parent);
      case 25:
        return deserializeTaggedTemplateExpression(pos, parent);
      case 26:
        return deserializeThisExpression(pos, parent);
      case 27:
        return deserializeUnaryExpression(pos, parent);
      case 28:
        return deserializeUpdateExpression(pos, parent);
      case 29:
        return deserializeYieldExpression(pos, parent);
      case 30:
        return deserializePrivateInExpression(pos, parent);
      case 31:
        return deserializeImportMeta(pos, parent);
      case 32:
        return deserializeNewTarget(pos, parent);
      case 33:
        return deserializeJSXElement(pos, parent);
      case 34:
        return deserializeJSXFragment(pos, parent);
      case 35:
        return deserializeTSAsExpression(pos, parent);
      case 36:
        return deserializeTSSatisfiesExpression(pos, parent);
      case 37:
        return deserializeTSTypeAssertion(pos, parent);
      case 38:
        return deserializeTSNonNullExpression(pos, parent);
      case 39:
        return deserializeTSInstantiationExpression(pos, parent);
      case 40:
        return deserializeV8IntrinsicExpression(pos, parent);
      case 48:
        return deserializeComputedMemberExpression(pos, parent);
      case 49:
        return deserializeStaticMemberExpression(pos, parent);
      case 50:
        return deserializePrivateFieldExpression(pos, parent);
      case 64:
        return deserializeSpreadElement(pos, parent);
      case 65:
        return deserializeElision(pos);
      default:
        return null;
    }
  },
  deserializeElision = (pos) => null,
  deserializeObjectExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ObjectExpression",
        properties: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.properties = deserializeVecObjectPropertyKind((pos + 16) | 0, node);
    return node;
  },
  deserializeObjectPropertyKind = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeObjectProperty(pos, parent);
      case 1:
        return deserializeObjectMethodProperty(pos, parent);
      case 2:
        return deserializeSpreadElement(pos, parent);
      default:
        return null;
    }
  },
  deserializeObjectProperty = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "Property",
        kind: "init",
        key: null,
        value: null,
        method: false,
        shorthand: uint8[(pos + 12) | 0] !== 0,
        computed: uint8[(pos + 16) | 0] < 64,
        optional: false,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.key = deserializePropertyKey((pos + 16) | 0, node);
    node.value = deserializeExpression((pos + 32) | 0, node);
    return node;
  },
  deserializeObjectMethodProperty = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "Property",
        kind: ENUM_PAYLOADS[uint8[(pos + 12) | 0]],
        key: null,
        value: null,
        method: uint8[(pos + 12) | 0] === 0,
        shorthand: false,
        computed: uint8[(pos + 16) | 0] < 64,
        optional: false,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.key = deserializePropertyKey((pos + 16) | 0, node);
    node.value = deserializeFunction(int32[pos32 + 8], node);
    return node;
  },
  deserializePropertyKey = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeBooleanLiteral(pos, parent);
      case 1:
        return deserializeNullLiteral(pos, parent);
      case 2:
        return deserializeNumericLiteral(pos, parent);
      case 3:
        return deserializeBigIntLiteral(pos, parent);
      case 4:
        return deserializeRegExpLiteral(pos, parent);
      case 5:
        return deserializeStringLiteral(pos, parent);
      case 6:
        return deserializeTemplateLiteral(pos, parent);
      case 7:
        return deserializeIdentifierReference(pos, parent);
      case 8:
        return deserializeSuper(pos, parent);
      case 9:
        return deserializeArrayExpression(pos, parent);
      case 10:
        return deserializeArrowFunctionExpression(pos, parent);
      case 11:
        return deserializeAssignmentExpression(pos, parent);
      case 12:
        return deserializeAwaitExpression(pos, parent);
      case 13:
        return deserializeBinaryExpression(pos, parent);
      case 14:
        return deserializeCallExpression(pos, parent);
      case 15:
        return deserializeChainExpression(pos, parent);
      case 16:
        return deserializeClass(pos, parent);
      case 17:
        return deserializeConditionalExpression(pos, parent);
      case 18:
        return deserializeFunction(pos, parent);
      case 19:
        return deserializeImportExpression(pos, parent);
      case 20:
        return deserializeLogicalExpression(pos, parent);
      case 21:
        return deserializeNewExpression(pos, parent);
      case 22:
        return deserializeObjectExpression(pos, parent);
      case 23:
        return deserializeParenthesizedExpression(pos, parent);
      case 24:
        return deserializeSequenceExpression(pos, parent);
      case 25:
        return deserializeTaggedTemplateExpression(pos, parent);
      case 26:
        return deserializeThisExpression(pos, parent);
      case 27:
        return deserializeUnaryExpression(pos, parent);
      case 28:
        return deserializeUpdateExpression(pos, parent);
      case 29:
        return deserializeYieldExpression(pos, parent);
      case 30:
        return deserializePrivateInExpression(pos, parent);
      case 31:
        return deserializeImportMeta(pos, parent);
      case 32:
        return deserializeNewTarget(pos, parent);
      case 33:
        return deserializeJSXElement(pos, parent);
      case 34:
        return deserializeJSXFragment(pos, parent);
      case 35:
        return deserializeTSAsExpression(pos, parent);
      case 36:
        return deserializeTSSatisfiesExpression(pos, parent);
      case 37:
        return deserializeTSTypeAssertion(pos, parent);
      case 38:
        return deserializeTSNonNullExpression(pos, parent);
      case 39:
        return deserializeTSInstantiationExpression(pos, parent);
      case 40:
        return deserializeV8IntrinsicExpression(pos, parent);
      case 48:
        return deserializeComputedMemberExpression(pos, parent);
      case 49:
        return deserializeStaticMemberExpression(pos, parent);
      case 50:
        return deserializePrivateFieldExpression(pos, parent);
      case 64:
        return deserializeIdentifierName(pos, parent);
      case 65:
        return deserializeStringLiteral(pos, parent);
      case 66:
        return deserializeNumericLiteral(pos, parent);
      case 67:
        return deserializeBigIntLiteral(pos, parent);
      case 68:
        return deserializePrivateIdentifier(pos, parent);
      default:
        return null;
    }
  },
  deserializeTemplateLiteral = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TemplateLiteral",
        quasis: null,
        expressions: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.quasis = deserializeVecTemplateElement((pos + 16) | 0, node);
    node.expressions = deserializeVecExpression((pos + 40) | 0, node);
    return node;
  },
  deserializeTaggedTemplateExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TaggedTemplateExpression",
        tag: null,
        typeArguments: null,
        quasi: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.tag = deserializeExpression((pos + 16) | 0, node);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0, node);
    node.quasi = deserializeTemplateLiteral((pos + 40) | 0, node);
    return node;
  },
  deserializeTemplateElement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      value = deserializeTemplateElementValue((pos + 16) | 0),
      tail = STATE.uint8[(pos + 12) | 0];
    return {
      type: "TemplateElement",
      value,
      tail: tail !== 0,
      start: (start = (int32[pos32] - 1) | 0),
      end: (end = (int32[pos32 + 1] + 2 - tail) | 0),
      range: [start, end],
      parent,
    };
  },
  deserializeTemplateElementValue = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        raw: null,
        cooked: null,
      },
      strOffset = (int32[pos32] - STATE.sourceStartPos) | 0;
    node.raw =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 2])
        : deserializeStrSlow(pos);
    node.cooked = deserializeOptionJSStr((pos + 16) | 0);
    return node;
  },
  deserializeComputedMemberExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "MemberExpression",
        object: null,
        property: null,
        optional: STATE.uint8[(pos + 12) | 0] !== 0,
        computed: true,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.object = deserializeExpression((pos + 16) | 0, node);
    node.property = deserializeExpression((pos + 32) | 0, node);
    return node;
  },
  deserializeStaticMemberExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "MemberExpression",
        object: null,
        property: null,
        optional: STATE.uint8[(pos + 12) | 0] !== 0,
        computed: false,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.object = deserializeExpression((pos + 16) | 0, node);
    node.property = deserializeIdentifierName((pos + 32) | 0, node);
    return node;
  },
  deserializePrivateFieldExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "MemberExpression",
        object: null,
        property: null,
        optional: STATE.uint8[(pos + 12) | 0] !== 0,
        computed: false,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.object = deserializeExpression((pos + 16) | 0, node);
    node.property = deserializePrivateIdentifier((pos + 32) | 0, node);
    return node;
  },
  deserializeCallExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "CallExpression",
        callee: null,
        typeArguments: null,
        arguments: null,
        optional: STATE.uint8[(pos + 12) | 0] !== 0,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.callee = deserializeExpression((pos + 16) | 0, node);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0, node);
    node.arguments = deserializeVecArgument((pos + 40) | 0, node);
    return node;
  },
  deserializeNewExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "NewExpression",
        callee: null,
        typeArguments: null,
        arguments: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.callee = deserializeExpression((pos + 16) | 0, node);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0, node);
    node.arguments = deserializeVecArgument((pos + 40) | 0, node);
    return node;
  },
  deserializeImportMeta = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start = int32[pos32],
      end = int32[pos32 + 1],
      node = {
        type: "MetaProperty",
        meta: null,
        property: null,
        start,
        end,
        range: [start, end],
        parent,
      },
      importEnd = end === 0 ? 0 : (start + 6) | 0;
    node.meta = {
      type: "Identifier",
      decorators: [],
      name: "import",
      optional: false,
      typeAnnotation: null,
      start,
      end: importEnd,
      range: [start, importEnd],
      parent: node,
    };
    var metaStart = end === 0 ? 0 : (end - 4) | 0;
    node.property = {
      type: "Identifier",
      decorators: [],
      name: "meta",
      optional: false,
      typeAnnotation: null,
      start: metaStart,
      end,
      range: [metaStart, end],
      parent: node,
    };
    return node;
  },
  deserializeNewTarget = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start = int32[pos32],
      end = int32[pos32 + 1],
      node = {
        type: "MetaProperty",
        meta: null,
        property: null,
        start,
        end,
        range: [start, end],
        parent,
      },
      newEnd = end === 0 ? 0 : (start + 3) | 0;
    node.meta = {
      type: "Identifier",
      decorators: [],
      name: "new",
      optional: false,
      typeAnnotation: null,
      start,
      end: newEnd,
      range: [start, newEnd],
      parent: node,
    };
    var targetStart = end === 0 ? 0 : (end - 6) | 0;
    node.property = {
      type: "Identifier",
      decorators: [],
      name: "target",
      optional: false,
      typeAnnotation: null,
      start: targetStart,
      end,
      range: [targetStart, end],
      parent: node,
    };
    return node;
  },
  deserializeSpreadElement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "SpreadElement",
        argument: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.argument = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeArgument = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeBooleanLiteral(pos, parent);
      case 1:
        return deserializeNullLiteral(pos, parent);
      case 2:
        return deserializeNumericLiteral(pos, parent);
      case 3:
        return deserializeBigIntLiteral(pos, parent);
      case 4:
        return deserializeRegExpLiteral(pos, parent);
      case 5:
        return deserializeStringLiteral(pos, parent);
      case 6:
        return deserializeTemplateLiteral(pos, parent);
      case 7:
        return deserializeIdentifierReference(pos, parent);
      case 8:
        return deserializeSuper(pos, parent);
      case 9:
        return deserializeArrayExpression(pos, parent);
      case 10:
        return deserializeArrowFunctionExpression(pos, parent);
      case 11:
        return deserializeAssignmentExpression(pos, parent);
      case 12:
        return deserializeAwaitExpression(pos, parent);
      case 13:
        return deserializeBinaryExpression(pos, parent);
      case 14:
        return deserializeCallExpression(pos, parent);
      case 15:
        return deserializeChainExpression(pos, parent);
      case 16:
        return deserializeClass(pos, parent);
      case 17:
        return deserializeConditionalExpression(pos, parent);
      case 18:
        return deserializeFunction(pos, parent);
      case 19:
        return deserializeImportExpression(pos, parent);
      case 20:
        return deserializeLogicalExpression(pos, parent);
      case 21:
        return deserializeNewExpression(pos, parent);
      case 22:
        return deserializeObjectExpression(pos, parent);
      case 23:
        return deserializeParenthesizedExpression(pos, parent);
      case 24:
        return deserializeSequenceExpression(pos, parent);
      case 25:
        return deserializeTaggedTemplateExpression(pos, parent);
      case 26:
        return deserializeThisExpression(pos, parent);
      case 27:
        return deserializeUnaryExpression(pos, parent);
      case 28:
        return deserializeUpdateExpression(pos, parent);
      case 29:
        return deserializeYieldExpression(pos, parent);
      case 30:
        return deserializePrivateInExpression(pos, parent);
      case 31:
        return deserializeImportMeta(pos, parent);
      case 32:
        return deserializeNewTarget(pos, parent);
      case 33:
        return deserializeJSXElement(pos, parent);
      case 34:
        return deserializeJSXFragment(pos, parent);
      case 35:
        return deserializeTSAsExpression(pos, parent);
      case 36:
        return deserializeTSSatisfiesExpression(pos, parent);
      case 37:
        return deserializeTSTypeAssertion(pos, parent);
      case 38:
        return deserializeTSNonNullExpression(pos, parent);
      case 39:
        return deserializeTSInstantiationExpression(pos, parent);
      case 40:
        return deserializeV8IntrinsicExpression(pos, parent);
      case 48:
        return deserializeComputedMemberExpression(pos, parent);
      case 49:
        return deserializeStaticMemberExpression(pos, parent);
      case 50:
        return deserializePrivateFieldExpression(pos, parent);
      case 64:
        return deserializeSpreadElement(pos, parent);
      default:
        return null;
    }
  },
  deserializeUpdateExpression = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "UpdateExpression",
        operator: ENUM_PAYLOADS[uint8[(pos + 12) | 0] + 106],
        prefix: uint8[(pos + 13) | 0] !== 0,
        argument: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.argument = deserializeSimpleAssignmentTarget((pos + 16) | 0, node);
    return node;
  },
  deserializeUnaryExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "UnaryExpression",
        operator: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 99],
        argument: null,
        prefix: true,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.argument = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeBinaryExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "BinaryExpression",
        left: null,
        operator: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 74],
        right: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.left = deserializeExpression((pos + 16) | 0, node);
    node.right = deserializeExpression((pos + 32) | 0, node);
    return node;
  },
  deserializePrivateInExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "BinaryExpression",
        left: null,
        operator: "in",
        right: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.left = deserializePrivateIdentifier((pos + 16) | 0, node);
    node.right = deserializeExpression((pos + 48) | 0, node);
    return node;
  },
  deserializeLogicalExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "LogicalExpression",
        left: null,
        operator: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 96],
        right: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.left = deserializeExpression((pos + 16) | 0, node);
    node.right = deserializeExpression((pos + 32) | 0, node);
    return node;
  },
  deserializeConditionalExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ConditionalExpression",
        test: null,
        consequent: null,
        alternate: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.test = deserializeExpression((pos + 16) | 0, node);
    node.consequent = deserializeExpression((pos + 32) | 0, node);
    node.alternate = deserializeExpression((pos + 48) | 0, node);
    return node;
  },
  deserializeAssignmentExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "AssignmentExpression",
        operator: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 58],
        left: null,
        right: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.left = deserializeAssignmentTarget((pos + 16) | 0, node);
    node.right = deserializeExpression((pos + 32) | 0, node);
    return node;
  },
  deserializeAssignmentTarget = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeIdentifierReference(pos, parent);
      case 1:
        return deserializeTSAsExpression(pos, parent);
      case 2:
        return deserializeTSSatisfiesExpression(pos, parent);
      case 3:
        return deserializeTSNonNullExpression(pos, parent);
      case 4:
        return deserializeTSTypeAssertion(pos, parent);
      case 8:
        return deserializeArrayAssignmentTarget(pos, parent);
      case 9:
        return deserializeObjectAssignmentTarget(pos, parent);
      case 48:
        return deserializeComputedMemberExpression(pos, parent);
      case 49:
        return deserializeStaticMemberExpression(pos, parent);
      case 50:
        return deserializePrivateFieldExpression(pos, parent);
      default:
        return null;
    }
  },
  deserializeSimpleAssignmentTarget = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeIdentifierReference(pos, parent);
      case 1:
        return deserializeTSAsExpression(pos, parent);
      case 2:
        return deserializeTSSatisfiesExpression(pos, parent);
      case 3:
        return deserializeTSNonNullExpression(pos, parent);
      case 4:
        return deserializeTSTypeAssertion(pos, parent);
      case 48:
        return deserializeComputedMemberExpression(pos, parent);
      case 49:
        return deserializeStaticMemberExpression(pos, parent);
      case 50:
        return deserializePrivateFieldExpression(pos, parent);
      default:
        return null;
    }
  },
  deserializeArrayAssignmentTarget = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ArrayPattern",
        decorators: [],
        elements: null,
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      elements = deserializeVecArrayAssignmentTargetElement((pos + 16) | 0, node),
      rest = deserializeOptionBoxAssignmentTargetRest((pos + 40) | 0, node);
    rest !== null && elements.push(rest);
    node.elements = elements;
    return node;
  },
  deserializeObjectAssignmentTarget = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ObjectPattern",
        decorators: [],
        properties: null,
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      properties = deserializeVecAssignmentTargetProperty((pos + 16) | 0, node),
      rest = deserializeOptionBoxAssignmentTargetRest((pos + 40) | 0, node);
    rest !== null && properties.push(rest);
    node.properties = properties;
    return node;
  },
  deserializeAssignmentTargetRest = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "RestElement",
        decorators: [],
        argument: null,
        optional: false,
        typeAnnotation: null,
        value: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.argument = deserializeAssignmentTarget((pos + 16) | 0, node);
    return node;
  },
  deserializeArrayAssignmentTargetElement = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeIdentifierReference(pos, parent);
      case 1:
        return deserializeTSAsExpression(pos, parent);
      case 2:
        return deserializeTSSatisfiesExpression(pos, parent);
      case 3:
        return deserializeTSNonNullExpression(pos, parent);
      case 4:
        return deserializeTSTypeAssertion(pos, parent);
      case 8:
        return deserializeArrayAssignmentTarget(pos, parent);
      case 9:
        return deserializeObjectAssignmentTarget(pos, parent);
      case 16:
        return deserializeAssignmentTargetWithDefault(pos, parent);
      case 48:
        return deserializeComputedMemberExpression(pos, parent);
      case 49:
        return deserializeStaticMemberExpression(pos, parent);
      case 50:
        return deserializePrivateFieldExpression(pos, parent);
      case 65:
        return deserializeElision(pos);
      default:
        return null;
    }
  },
  deserializeAssignmentTargetMaybeDefault = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeIdentifierReference(pos, parent);
      case 1:
        return deserializeTSAsExpression(pos, parent);
      case 2:
        return deserializeTSSatisfiesExpression(pos, parent);
      case 3:
        return deserializeTSNonNullExpression(pos, parent);
      case 4:
        return deserializeTSTypeAssertion(pos, parent);
      case 8:
        return deserializeArrayAssignmentTarget(pos, parent);
      case 9:
        return deserializeObjectAssignmentTarget(pos, parent);
      case 16:
        return deserializeAssignmentTargetWithDefault(pos, parent);
      case 48:
        return deserializeComputedMemberExpression(pos, parent);
      case 49:
        return deserializeStaticMemberExpression(pos, parent);
      case 50:
        return deserializePrivateFieldExpression(pos, parent);
      default:
        return null;
    }
  },
  deserializeAssignmentTargetWithDefault = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "AssignmentPattern",
        decorators: [],
        left: null,
        right: null,
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.left = deserializeAssignmentTarget((pos + 16) | 0, node);
    node.right = deserializeExpression((pos + 32) | 0, node);
    return node;
  },
  deserializeAssignmentTargetProperty = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeAssignmentTargetPropertyIdentifier(pos, parent);
      case 1:
        return deserializeAssignmentTargetPropertyProperty(pos, parent);
      default:
        return null;
    }
  },
  deserializeAssignmentTargetPropertyIdentifier = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start = int32[pos32],
      end = int32[pos32 + 1],
      node = {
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
      },
      key = deserializeIdentifierReference((pos + 16) | 0, node);
    node.key = key; // Clone `key`
    var keyStart,
      keyEnd,
      value = {
        type: "Identifier",
        decorators: [],
        name: key.name,
        optional: false,
        typeAnnotation: null,
        start: (keyStart = key.start),
        end: (keyEnd = key.end),
        range: [keyStart, keyEnd],
        parent: node,
      },
      init = deserializeOptionExpression((pos + 48) | 0, node);
    if (init !== null) {
      var left = value;
      value = {
        type: "AssignmentPattern",
        decorators: [],
        left,
        right: init,
        optional: false,
        typeAnnotation: null,
        start,
        end,
        range: [start, end],
        parent: node,
      };
      left.parent = value;
      init.parent = value;
    }
    node.value = value;
    return node;
  },
  deserializeAssignmentTargetPropertyProperty = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "Property",
        kind: "init",
        key: null,
        value: null,
        method: false,
        shorthand: false,
        computed: STATE.uint8[(pos + 16) | 0] < 64,
        optional: false,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.key = deserializePropertyKey((pos + 16) | 0, node);
    node.value = deserializeAssignmentTargetMaybeDefault((pos + 32) | 0, node);
    return node;
  },
  deserializeSequenceExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "SequenceExpression",
        expressions: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.expressions = deserializeVecExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeSuper = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "Super",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeAwaitExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "AwaitExpression",
        argument: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.argument = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeChainExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ChainExpression",
        expression: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.expression = deserializeChainElement((pos + 16) | 0, node);
    return node;
  },
  deserializeChainElement = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeCallExpression(pos, parent);
      case 1:
        return deserializeTSNonNullExpression(pos, parent);
      case 48:
        return deserializeComputedMemberExpression(pos, parent);
      case 49:
        return deserializeStaticMemberExpression(pos, parent);
      case 50:
        return deserializePrivateFieldExpression(pos, parent);
      default:
        return null;
    }
  },
  deserializeParenthesizedExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ParenthesizedExpression",
        expression: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.expression = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeStatement = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeBlockStatement(pos, parent);
      case 1:
        return deserializeBreakStatement(pos, parent);
      case 2:
        return deserializeContinueStatement(pos, parent);
      case 3:
        return deserializeDebuggerStatement(pos, parent);
      case 4:
        return deserializeDoWhileStatement(pos, parent);
      case 5:
        return deserializeEmptyStatement(pos, parent);
      case 6:
        return deserializeExpressionStatement(pos, parent);
      case 7:
        return deserializeForInStatement(pos, parent);
      case 8:
        return deserializeForOfStatement(pos, parent);
      case 9:
        return deserializeForStatement(pos, parent);
      case 10:
        return deserializeIfStatement(pos, parent);
      case 11:
        return deserializeLabeledStatement(pos, parent);
      case 12:
        return deserializeReturnStatement(pos, parent);
      case 13:
        return deserializeSwitchStatement(pos, parent);
      case 14:
        return deserializeThrowStatement(pos, parent);
      case 15:
        return deserializeTryStatement(pos, parent);
      case 16:
        return deserializeWhileStatement(pos, parent);
      case 17:
        return deserializeWithStatement(pos, parent);
      case 32:
        return deserializeVariableDeclaration(pos, parent);
      case 33:
        return deserializeFunction(pos, parent);
      case 34:
        return deserializeClass(pos, parent);
      case 35:
        return deserializeTSTypeAliasDeclaration(pos, parent);
      case 36:
        return deserializeTSInterfaceDeclaration(pos, parent);
      case 37:
        return deserializeTSEnumDeclaration(pos, parent);
      case 38:
        return deserializeTSExternalModuleDeclaration(pos, parent);
      case 39:
        return deserializeTSNamespaceDeclaration(pos, parent);
      case 40:
        return deserializeTSGlobalDeclaration(pos, parent);
      case 41:
        return deserializeTSImportEqualsDeclaration(pos, parent);
      case 64:
        return deserializeImportDeclaration(pos, parent);
      case 65:
        return deserializeExportAllDeclaration(pos, parent);
      case 66:
        return deserializeExportDefaultDeclaration(pos, parent);
      case 67:
        return deserializeExportDeclaration(pos, parent);
      case 68:
        return deserializeExportNamedDeclaration(pos, parent);
      case 69:
        return deserializeExportFromDeclaration(pos, parent);
      case 70:
        return deserializeTSExportAssignment(pos, parent);
      case 71:
        return deserializeTSNamespaceExportDeclaration(pos, parent);
      default:
        return null;
    }
  },
  deserializeDirective = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ExpressionStatement",
        expression: null,
        directive: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.expression = deserializeStringLiteral((pos + 16) | 0, node);
    var strOffset = (int32[pos32 + 16] - STATE.sourceStartPos) | 0;
    node.directive =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 18])
        : deserializeStrSlow((pos + 64) | 0);
    return node;
  },
  deserializeHashbang = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "Hashbang",
        value: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.value =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    return node;
  },
  deserializeBlockStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "BlockStatement",
        body: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.body = deserializeVecStatement((pos + 16) | 0, node);
    return node;
  },
  deserializeDeclaration = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 32:
        return deserializeVariableDeclaration(pos, parent);
      case 33:
        return deserializeFunction(pos, parent);
      case 34:
        return deserializeClass(pos, parent);
      case 35:
        return deserializeTSTypeAliasDeclaration(pos, parent);
      case 36:
        return deserializeTSInterfaceDeclaration(pos, parent);
      case 37:
        return deserializeTSEnumDeclaration(pos, parent);
      case 38:
        return deserializeTSExternalModuleDeclaration(pos, parent);
      case 39:
        return deserializeTSNamespaceDeclaration(pos, parent);
      case 40:
        return deserializeTSGlobalDeclaration(pos, parent);
      case 41:
        return deserializeTSImportEqualsDeclaration(pos, parent);
      default:
        return null;
    }
  },
  deserializeVariableDeclaration = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "VariableDeclaration",
        kind: ENUM_PAYLOADS[uint8[(pos + 12) | 0] + 3],
        declarations: null,
        declare: uint8[(pos + 13) | 0] !== 0,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.declarations = deserializeVecVariableDeclarator((pos + 16) | 0, node);
    return node;
  },
  deserializeVariableDeclarator = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "VariableDeclarator",
        id: null,
        init: null,
        definite: STATE.uint8[(pos + 12) | 0] !== 0,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      pattern = deserializeBindingPattern((pos + 16) | 0, node),
      // This is an `Option<Box<TSTypeAnnotation>>`. 0 means `None`.
      typeAnnotationPtr = int32[pos32 + 8];
    if (typeAnnotationPtr !== 0) {
      var typeAnnotation = (pattern.typeAnnotation = deserializeTSTypeAnnotation(
        typeAnnotationPtr,
        pattern,
      ));
      pattern.range[1] = pattern.end = typeAnnotation.end;
    }
    node.id = pattern;
    node.init = deserializeOptionExpression((pos + 40) | 0, node);
    return node;
  },
  deserializeEmptyStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "EmptyStatement",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeExpressionStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ExpressionStatement",
        expression: null,
        directive: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.expression = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeIfStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "IfStatement",
        test: null,
        consequent: null,
        alternate: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.test = deserializeExpression((pos + 16) | 0, node);
    node.consequent = deserializeStatement((pos + 32) | 0, node);
    node.alternate = deserializeOptionStatement((pos + 48) | 0, node);
    return node;
  },
  deserializeDoWhileStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "DoWhileStatement",
        body: null,
        test: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.body = deserializeStatement((pos + 16) | 0, node);
    node.test = deserializeExpression((pos + 32) | 0, node);
    return node;
  },
  deserializeWhileStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "WhileStatement",
        test: null,
        body: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.test = deserializeExpression((pos + 16) | 0, node);
    node.body = deserializeStatement((pos + 32) | 0, node);
    return node;
  },
  deserializeForStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ForStatement",
        init: null,
        test: null,
        update: null,
        body: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.init = deserializeOptionForStatementInit((pos + 16) | 0, node);
    node.test = deserializeOptionExpression((pos + 32) | 0, node);
    node.update = deserializeOptionExpression((pos + 48) | 0, node);
    node.body = deserializeStatement((pos + 64) | 0, node);
    return node;
  },
  deserializeForStatementInit = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeBooleanLiteral(pos, parent);
      case 1:
        return deserializeNullLiteral(pos, parent);
      case 2:
        return deserializeNumericLiteral(pos, parent);
      case 3:
        return deserializeBigIntLiteral(pos, parent);
      case 4:
        return deserializeRegExpLiteral(pos, parent);
      case 5:
        return deserializeStringLiteral(pos, parent);
      case 6:
        return deserializeTemplateLiteral(pos, parent);
      case 7:
        return deserializeIdentifierReference(pos, parent);
      case 8:
        return deserializeSuper(pos, parent);
      case 9:
        return deserializeArrayExpression(pos, parent);
      case 10:
        return deserializeArrowFunctionExpression(pos, parent);
      case 11:
        return deserializeAssignmentExpression(pos, parent);
      case 12:
        return deserializeAwaitExpression(pos, parent);
      case 13:
        return deserializeBinaryExpression(pos, parent);
      case 14:
        return deserializeCallExpression(pos, parent);
      case 15:
        return deserializeChainExpression(pos, parent);
      case 16:
        return deserializeClass(pos, parent);
      case 17:
        return deserializeConditionalExpression(pos, parent);
      case 18:
        return deserializeFunction(pos, parent);
      case 19:
        return deserializeImportExpression(pos, parent);
      case 20:
        return deserializeLogicalExpression(pos, parent);
      case 21:
        return deserializeNewExpression(pos, parent);
      case 22:
        return deserializeObjectExpression(pos, parent);
      case 23:
        return deserializeParenthesizedExpression(pos, parent);
      case 24:
        return deserializeSequenceExpression(pos, parent);
      case 25:
        return deserializeTaggedTemplateExpression(pos, parent);
      case 26:
        return deserializeThisExpression(pos, parent);
      case 27:
        return deserializeUnaryExpression(pos, parent);
      case 28:
        return deserializeUpdateExpression(pos, parent);
      case 29:
        return deserializeYieldExpression(pos, parent);
      case 30:
        return deserializePrivateInExpression(pos, parent);
      case 31:
        return deserializeImportMeta(pos, parent);
      case 32:
        return deserializeNewTarget(pos, parent);
      case 33:
        return deserializeJSXElement(pos, parent);
      case 34:
        return deserializeJSXFragment(pos, parent);
      case 35:
        return deserializeTSAsExpression(pos, parent);
      case 36:
        return deserializeTSSatisfiesExpression(pos, parent);
      case 37:
        return deserializeTSTypeAssertion(pos, parent);
      case 38:
        return deserializeTSNonNullExpression(pos, parent);
      case 39:
        return deserializeTSInstantiationExpression(pos, parent);
      case 40:
        return deserializeV8IntrinsicExpression(pos, parent);
      case 48:
        return deserializeComputedMemberExpression(pos, parent);
      case 49:
        return deserializeStaticMemberExpression(pos, parent);
      case 50:
        return deserializePrivateFieldExpression(pos, parent);
      case 64:
        return deserializeVariableDeclaration(pos, parent);
      default:
        return null;
    }
  },
  deserializeForInStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ForInStatement",
        left: null,
        right: null,
        body: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.left = deserializeForStatementLeft((pos + 16) | 0, node);
    node.right = deserializeExpression((pos + 32) | 0, node);
    node.body = deserializeStatement((pos + 48) | 0, node);
    return node;
  },
  deserializeForStatementLeft = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeIdentifierReference(pos, parent);
      case 1:
        return deserializeTSAsExpression(pos, parent);
      case 2:
        return deserializeTSSatisfiesExpression(pos, parent);
      case 3:
        return deserializeTSNonNullExpression(pos, parent);
      case 4:
        return deserializeTSTypeAssertion(pos, parent);
      case 8:
        return deserializeArrayAssignmentTarget(pos, parent);
      case 9:
        return deserializeObjectAssignmentTarget(pos, parent);
      case 16:
        return deserializeVariableDeclaration(pos, parent);
      case 48:
        return deserializeComputedMemberExpression(pos, parent);
      case 49:
        return deserializeStaticMemberExpression(pos, parent);
      case 50:
        return deserializePrivateFieldExpression(pos, parent);
      default:
        return null;
    }
  },
  deserializeForOfStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ForOfStatement",
        await: STATE.uint8[(pos + 64) | 0] !== 0,
        left: null,
        right: null,
        body: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.left = deserializeForStatementLeft((pos + 16) | 0, node);
    node.right = deserializeExpression((pos + 32) | 0, node);
    node.body = deserializeStatement((pos + 48) | 0, node);
    return node;
  },
  deserializeContinueStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ContinueStatement",
        label: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.label = deserializeOptionLabelIdentifier((pos + 16) | 0, node);
    return node;
  },
  deserializeBreakStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "BreakStatement",
        label: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.label = deserializeOptionLabelIdentifier((pos + 16) | 0, node);
    return node;
  },
  deserializeReturnStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ReturnStatement",
        argument: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.argument = deserializeOptionExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeWithStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "WithStatement",
        object: null,
        body: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.object = deserializeExpression((pos + 16) | 0, node);
    node.body = deserializeStatement((pos + 32) | 0, node);
    return node;
  },
  deserializeSwitchStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "SwitchStatement",
        discriminant: null,
        cases: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.discriminant = deserializeExpression((pos + 16) | 0, node);
    node.cases = deserializeVecSwitchCase((pos + 32) | 0, node);
    return node;
  },
  deserializeSwitchCase = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "SwitchCase",
        test: null,
        consequent: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.test = deserializeOptionExpression((pos + 16) | 0, node);
    node.consequent = deserializeVecStatement((pos + 32) | 0, node);
    return node;
  },
  deserializeLabeledStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "LabeledStatement",
        label: null,
        body: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.label = deserializeLabelIdentifier((pos + 16) | 0, node);
    node.body = deserializeStatement((pos + 48) | 0, node);
    return node;
  },
  deserializeThrowStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ThrowStatement",
        argument: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.argument = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeTryStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TryStatement",
        block: null,
        handler: null,
        finalizer: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.block = deserializeBlockStatement(int32[pos32 + 4], node);
    node.handler = deserializeOptionBoxCatchClause((pos + 24) | 0, node);
    node.finalizer = deserializeOptionBoxBlockStatement((pos + 32) | 0, node);
    return node;
  },
  deserializeCatchClause = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "CatchClause",
        param: null,
        body: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.param = deserializeOptionCatchParameter((pos + 16) | 0, node);
    node.body = deserializeBlockStatement(int32[pos32 + 14], node);
    return node;
  },
  deserializeCatchParameter = (pos, parent) => {
    var pattern = deserializeBindingPattern((pos + 16) | 0, parent),
      // This is an `Option<Box<TSTypeAnnotation>>`. 0 means `None`.
      typeAnnotationPtr = STATE.int32[(pos >> 2) + 8];
    if (typeAnnotationPtr !== 0) {
      var typeAnnotation = (pattern.typeAnnotation = deserializeTSTypeAnnotation(
        typeAnnotationPtr,
        pattern,
      ));
      pattern.range[1] = pattern.end = typeAnnotation.end;
    }
    return pattern;
  },
  deserializeDebuggerStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "DebuggerStatement",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeBindingPattern = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeBindingIdentifier(pos, parent);
      case 1:
        return deserializeObjectPattern(pos, parent);
      case 2:
        return deserializeArrayPattern(pos, parent);
      case 3:
        return deserializeAssignmentPattern(pos, parent);
      default:
        return null;
    }
  },
  deserializeAssignmentPattern = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "AssignmentPattern",
        decorators: [],
        left: null,
        right: null,
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.left = deserializeBindingPattern((pos + 16) | 0, node);
    node.right = deserializeExpression((pos + 32) | 0, node);
    return node;
  },
  deserializeObjectPattern = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ObjectPattern",
        decorators: [],
        properties: null,
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      properties = deserializeVecBindingProperty((pos + 16) | 0, node),
      rest = deserializeOptionBoxBindingRestElement((pos + 40) | 0, node);
    rest !== null && properties.push(rest);
    node.properties = properties;
    return node;
  },
  deserializeBindingProperty = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "Property",
        kind: "init",
        key: null,
        value: null,
        method: false,
        shorthand: uint8[(pos + 12) | 0] !== 0,
        computed: uint8[(pos + 16) | 0] < 64,
        optional: false,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.key = deserializePropertyKey((pos + 16) | 0, node);
    node.value = deserializeBindingPattern((pos + 32) | 0, node);
    return node;
  },
  deserializeArrayPattern = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ArrayPattern",
        decorators: [],
        elements: null,
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      elements = deserializeVecArrayPatternElement((pos + 16) | 0, node),
      rest = deserializeOptionBoxBindingRestElement((pos + 40) | 0, node);
    rest !== null && elements.push(rest);
    node.elements = elements;
    return node;
  },
  deserializeArrayPatternElement = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeBindingIdentifier(pos, parent);
      case 1:
        return deserializeObjectPattern(pos, parent);
      case 2:
        return deserializeArrayPattern(pos, parent);
      case 3:
        return deserializeAssignmentPattern(pos, parent);
      case 65:
        return deserializeElision(pos);
      default:
        return null;
    }
  },
  deserializeBindingRestElement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "RestElement",
        decorators: [],
        argument: null,
        optional: false,
        typeAnnotation: null,
        value: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.argument = deserializeBindingPattern((pos + 16) | 0, node);
    return node;
  },
  deserializeFunction = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: ENUM_PAYLOADS[uint8[(pos + 88) | 0] + 8],
        id: null,
        generator: uint8[(pos + 89) | 0] !== 0,
        async: uint8[(pos + 90) | 0] !== 0,
        declare: uint8[(pos + 91) | 0] !== 0,
        typeParameters: null,
        params: null,
        returnType: null,
        body: null,
        expression: false,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.id = deserializeOptionBindingIdentifier((pos + 16) | 0, node);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 48) | 0, node);
    var params = deserializeFormalParameters(int32[pos32 + 16], node),
      // This is an `Option<Box<TSThisParameter>>`. 0 means `None`.
      thisParamPtr = int32[pos32 + 14];
    thisParamPtr !== 0 && params.unshift(deserializeTSThisParameter(thisParamPtr, node));
    node.params = params;
    node.returnType = deserializeOptionBoxTSTypeAnnotation((pos + 72) | 0, node);
    node.body = deserializeOptionBoxFunctionBody((pos + 80) | 0, node);
    return node;
  },
  deserializeFormalParameters = (pos, parent) => {
    var { int32 } = STATE,
      params = deserializeVecFormalParameter((pos + 16) | 0, parent);
    pos = int32[(pos >> 2) + 10];
    if (pos !== 0) {
      var start,
        end,
        decorators,
        rest = {
          type: "RestElement",
          decorators: [],
          argument: null,
          optional: false,
          typeAnnotation: null,
          value: null,
          start: (start = int32[(pos >> 2) + 10]),
          end: (end = int32[(pos >> 2) + 11]),
          range: [start, end],
          parent,
        };
      rest.argument = deserializeBindingPattern((pos + 56) | 0, rest);
      // `rest` already has `decorators: []`. Only replace it if there are any decorators.
      if (int32[(pos >> 2) + 6] !== 0) {
        decorators = rest.decorators = deserializeVecDecorator((pos + 16) | 0, rest);
        rest.range[0] = rest.start = decorators[0].start;
      }
      // This is an `Option<Box<TSTypeAnnotation>>`. 0 means `None`.
      var typeAnnotationPtr = int32[(pos >> 2) + 18];
      if (typeAnnotationPtr !== 0) {
        var typeAnnotation = (rest.typeAnnotation = deserializeTSTypeAnnotation(
          typeAnnotationPtr,
          rest,
        ));
        rest.range[1] = rest.end = typeAnnotation.end;
      }
      params.push(rest);
    }
    return params;
  },
  deserializeFormalParameter = (pos, parent) => {
    // Variables used only in TS or only in JS AST are declared here, not in the blocks
    // which use them, so the minifier can remove them when it removes those blocks
    var { int32, uint8 } = STATE,
      pos32 = pos >> 2,
      param,
      start,
      end,
      accessibility,
      readonly,
      override,
      optional,
      leftTypeAnnotation,
      typeAnnotation,
      pattern,
      initializer,
      assignStart,
      assignEnd,
      assignParam,
      patternTypeAnnotation,
      paramOptional,
      paramTypeAnnotation,
      hasInitializer = int32[pos32 + 16] !== 0;
    accessibility = ENUM_PAYLOADS[(uint8[(pos + 13) | 0] & 3) + 34];
    readonly = uint8[(pos + 14) | 0] !== 0;
    override = uint8[(pos + 15) | 0] !== 0;
    if (accessibility === null && !readonly && !override) {
      optional = uint8[(pos + 12) | 0] !== 0;
      if (hasInitializer) {
        param = {
          type: "AssignmentPattern",
          decorators: null,
          left: null,
          right: null,
          optional,
          typeAnnotation: null,
          start: (start = int32[pos32]),
          end: (end = int32[pos32 + 1]),
          range: [start, end],
          parent,
        };
        param.decorators = deserializeVecDecorator((pos + 16) | 0, param);
        pattern = param.left = deserializeBindingPattern((pos + 40) | 0, param);
        var typeAnnotationPtr = int32[pos32 + 14];
        if (typeAnnotationPtr !== 0) {
          leftTypeAnnotation = pattern.typeAnnotation = deserializeTSTypeAnnotation(
            typeAnnotationPtr,
            pattern,
          );
          pattern.range[1] = pattern.end = leftTypeAnnotation.end;
        }
        param.right = deserializeOptionBoxExpression((pos + 64) | 0, param);
      } else {
        param = deserializeBindingPattern((pos + 40) | 0, parent);
        int32[pos32 + 6] !== 0
          && (param.decorators = deserializeVecDecorator((pos + 16) | 0, param));
        param.optional = optional;
        var typeAnnotationPtr = int32[pos32 + 14];
        if (typeAnnotationPtr !== 0) {
          typeAnnotation = param.typeAnnotation = deserializeTSTypeAnnotation(
            typeAnnotationPtr,
            param,
          );
          param.range[1] = param.end = typeAnnotation.end;
        } else optional && (param.range[1] = param.end = int32[pos32 + 1]);
      }
    } else {
      param = {
        type: "TSParameterProperty",
        accessibility,
        decorators: null,
        override,
        parameter: null,
        readonly,
        static: false,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
      param.decorators = deserializeVecDecorator((pos + 16) | 0, param);
      if (hasInitializer) {
        pattern = deserializeBindingPattern((pos + 40) | 0, param);
        initializer = deserializeOptionBoxExpression((pos + 64) | 0, param);
        assignParam = {
          type: "AssignmentPattern",
          decorators: [],
          left: null,
          right: null,
          optional: false,
          typeAnnotation: null,
          start: (assignStart = pattern.start),
          end: (assignEnd = initializer.end),
          range: [assignStart, assignEnd],
          parent: param,
        };
        assignParam.left = pattern;
        pattern.parent = assignParam;
        var typeAnnotationPtr = int32[pos32 + 14];
        if (typeAnnotationPtr !== 0) {
          patternTypeAnnotation = pattern.typeAnnotation = deserializeTSTypeAnnotation(
            typeAnnotationPtr,
            pattern,
          );
          pattern.range[1] = pattern.end = patternTypeAnnotation.end;
        }
        assignParam.right = initializer;
        initializer !== null && (initializer.parent = assignParam);
        param.parameter = assignParam;
      } else {
        pattern = param.parameter = deserializeBindingPattern((pos + 40) | 0, param);
        paramOptional = uint8[(pos + 12) | 0] !== 0;
        pattern.optional = paramOptional;
        var typeAnnotationPtr = int32[pos32 + 14];
        if (typeAnnotationPtr !== 0) {
          paramTypeAnnotation = pattern.typeAnnotation = deserializeTSTypeAnnotation(
            typeAnnotationPtr,
            pattern,
          );
          pattern.range[1] = pattern.end = paramTypeAnnotation.end;
        } else paramOptional && (pattern.range[1] = pattern.end = int32[pos32 + 1]);
      }
    }
    return param;
  },
  deserializeFunctionBody = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "BlockStatement",
        body: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.body =
      int32[pos32 + 6] === 0
        ? deserializeVecStatement((pos + 40) | 0, node)
        : deserializeVecStatement(
            (pos + 40) | 0,
            node,
            deserializeVecDirective((pos + 16) | 0, node),
          );
    return node;
  },
  deserializeArrowFunctionBody = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeBooleanLiteral(pos, parent);
      case 1:
        return deserializeNullLiteral(pos, parent);
      case 2:
        return deserializeNumericLiteral(pos, parent);
      case 3:
        return deserializeBigIntLiteral(pos, parent);
      case 4:
        return deserializeRegExpLiteral(pos, parent);
      case 5:
        return deserializeStringLiteral(pos, parent);
      case 6:
        return deserializeTemplateLiteral(pos, parent);
      case 7:
        return deserializeIdentifierReference(pos, parent);
      case 8:
        return deserializeSuper(pos, parent);
      case 9:
        return deserializeArrayExpression(pos, parent);
      case 10:
        return deserializeArrowFunctionExpression(pos, parent);
      case 11:
        return deserializeAssignmentExpression(pos, parent);
      case 12:
        return deserializeAwaitExpression(pos, parent);
      case 13:
        return deserializeBinaryExpression(pos, parent);
      case 14:
        return deserializeCallExpression(pos, parent);
      case 15:
        return deserializeChainExpression(pos, parent);
      case 16:
        return deserializeClass(pos, parent);
      case 17:
        return deserializeConditionalExpression(pos, parent);
      case 18:
        return deserializeFunction(pos, parent);
      case 19:
        return deserializeImportExpression(pos, parent);
      case 20:
        return deserializeLogicalExpression(pos, parent);
      case 21:
        return deserializeNewExpression(pos, parent);
      case 22:
        return deserializeObjectExpression(pos, parent);
      case 23:
        return deserializeParenthesizedExpression(pos, parent);
      case 24:
        return deserializeSequenceExpression(pos, parent);
      case 25:
        return deserializeTaggedTemplateExpression(pos, parent);
      case 26:
        return deserializeThisExpression(pos, parent);
      case 27:
        return deserializeUnaryExpression(pos, parent);
      case 28:
        return deserializeUpdateExpression(pos, parent);
      case 29:
        return deserializeYieldExpression(pos, parent);
      case 30:
        return deserializePrivateInExpression(pos, parent);
      case 31:
        return deserializeImportMeta(pos, parent);
      case 32:
        return deserializeNewTarget(pos, parent);
      case 33:
        return deserializeJSXElement(pos, parent);
      case 34:
        return deserializeJSXFragment(pos, parent);
      case 35:
        return deserializeTSAsExpression(pos, parent);
      case 36:
        return deserializeTSSatisfiesExpression(pos, parent);
      case 37:
        return deserializeTSTypeAssertion(pos, parent);
      case 38:
        return deserializeTSNonNullExpression(pos, parent);
      case 39:
        return deserializeTSInstantiationExpression(pos, parent);
      case 40:
        return deserializeV8IntrinsicExpression(pos, parent);
      case 48:
        return deserializeComputedMemberExpression(pos, parent);
      case 49:
        return deserializeStaticMemberExpression(pos, parent);
      case 50:
        return deserializePrivateFieldExpression(pos, parent);
      case 64:
        return deserializeFunctionBody(pos, parent);
      default:
        return null;
    }
  },
  deserializeArrowFunctionExpression = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ArrowFunctionExpression",
        expression: uint8[(pos + 40) | 0] !== 64,
        async: uint8[(pos + 56) | 0] !== 0,
        typeParameters: null,
        params: null,
        returnType: null,
        body: null,
        id: null,
        generator: false,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 16) | 0, node);
    node.params = deserializeFormalParameters(int32[pos32 + 6], node);
    node.returnType = deserializeOptionBoxTSTypeAnnotation((pos + 32) | 0, node);
    node.body = deserializeArrowFunctionBody((pos + 40) | 0, node);
    return node;
  },
  deserializeYieldExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "YieldExpression",
        delegate: STATE.uint8[(pos + 12) | 0] !== 0,
        argument: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.argument = deserializeOptionExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeClass = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: ENUM_PAYLOADS[uint8[(pos + 136) | 0] + 16],
        decorators: null,
        id: null,
        typeParameters: null,
        superClass: null,
        superTypeArguments: null,
        implements: null,
        body: null,
        abstract: uint8[(pos + 137) | 0] !== 0,
        declare: uint8[(pos + 138) | 0] !== 0,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      superClass = deserializeOptionExpression((pos + 80) | 0, node);
    node.decorators = deserializeVecDecorator((pos + 16) | 0, node);
    node.id = deserializeOptionBindingIdentifier((pos + 40) | 0, node);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 72) | 0, node);
    node.superClass = superClass;
    node.superTypeArguments =
      superClass === null
        ? null
        : deserializeOptionBoxTSTypeParameterInstantiation((pos + 96) | 0, node);
    node.implements = deserializeVecTSClassImplements((pos + 104) | 0, node);
    node.body = deserializeClassBody(int32[pos32 + 32], node);
    return node;
  },
  deserializeClassBody = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ClassBody",
        body: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.body = deserializeVecClassElement((pos + 16) | 0, node);
    return node;
  },
  deserializeClassElement = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeStaticBlock(pos, parent);
      case 1:
        return deserializeMethodDefinition(pos, parent);
      case 2:
        return deserializePropertyDefinition(pos, parent);
      case 3:
        return deserializeAccessorProperty(pos, parent);
      case 4:
        return deserializeTSIndexSignature(pos, parent);
      default:
        return null;
    }
  },
  deserializeMethodDefinition = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: ENUM_PAYLOADS[uint8[(pos + 12) | 0] + 18],
        decorators: null,
        key: null,
        value: null,
        kind: ENUM_PAYLOADS[uint8[(pos + 13) | 0] + 22],
        computed: uint8[(pos + 40) | 0] < 64,
        static: uint8[(pos + 14) | 0] !== 0,
        override: uint8[(pos + 15) | 0] !== 0,
        optional: uint8[(pos + 64) | 0] !== 0,
        accessibility: ENUM_PAYLOADS[(uint8[(pos + 65) | 0] & 3) + 34],
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.decorators = deserializeVecDecorator((pos + 16) | 0, node);
    node.key = deserializePropertyKey((pos + 40) | 0, node);
    node.value = deserializeFunction(int32[pos32 + 14], node);
    return node;
  },
  deserializePropertyDefinition = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: ENUM_PAYLOADS[uint8[(pos + 12) | 0] + 20],
        decorators: null,
        key: null,
        typeAnnotation: null,
        value: null,
        computed: uint8[(pos + 40) | 0] < 64,
        static: uint8[(pos + 13) | 0] !== 0,
        declare: uint8[(pos + 14) | 0] !== 0,
        override: uint8[(pos + 15) | 0] !== 0,
        optional: uint8[(pos + 80) | 0] !== 0,
        definite: uint8[(pos + 81) | 0] !== 0,
        readonly: uint8[(pos + 82) | 0] !== 0,
        accessibility: ENUM_PAYLOADS[(uint8[(pos + 83) | 0] & 3) + 34],
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.decorators = deserializeVecDecorator((pos + 16) | 0, node);
    node.key = deserializePropertyKey((pos + 40) | 0, node);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation((pos + 56) | 0, node);
    node.value = deserializeOptionExpression((pos + 64) | 0, node);
    return node;
  },
  deserializePrivateIdentifier = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "PrivateIdentifier",
        name: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.name =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    return node;
  },
  deserializeStaticBlock = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "StaticBlock",
        body: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.body = deserializeVecStatement((pos + 16) | 0, node);
    return node;
  },
  deserializeAccessorProperty = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: ENUM_PAYLOADS[uint8[(pos + 12) | 0] + 26],
        decorators: null,
        key: null,
        typeAnnotation: null,
        value: null,
        computed: uint8[(pos + 40) | 0] < 64,
        static: uint8[(pos + 13) | 0] !== 0,
        override: uint8[(pos + 14) | 0] !== 0,
        definite: uint8[(pos + 15) | 0] !== 0,
        accessibility: ENUM_PAYLOADS[(uint8[(pos + 80) | 0] & 3) + 34],
        declare: false,
        optional: false,
        readonly: false,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.decorators = deserializeVecDecorator((pos + 16) | 0, node);
    node.key = deserializePropertyKey((pos + 40) | 0, node);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation((pos + 56) | 0, node);
    node.value = deserializeOptionExpression((pos + 64) | 0, node);
    return node;
  },
  deserializeImportExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ImportExpression",
        source: null,
        options: null,
        phase: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 28],
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.source = deserializeExpression((pos + 16) | 0, node);
    node.options = deserializeOptionExpression((pos + 32) | 0, node);
    return node;
  },
  deserializeImportDeclaration = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ImportDeclaration",
        specifiers: null,
        source: null,
        phase: ENUM_PAYLOADS[uint8[(pos + 12) | 0] + 28],
        attributes: null,
        importKind: ENUM_PAYLOADS[uint8[(pos + 13) | 0] + 47],
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    // This is an `Option<Vec<ImportDeclarationSpecifier>>`. 0 means `None`.
    node.specifiers =
      int32[pos32 + 4] === 0 ? [] : deserializeVecImportDeclarationSpecifier((pos + 16) | 0, node);
    node.source = deserializeStringLiteral((pos + 40) | 0, node);
    var withClausePos = int32[pos32 + 22];
    node.attributes =
      withClausePos === 0 ? [] : deserializeVecImportAttribute((withClausePos + 16) | 0, node);
    return node;
  },
  deserializeImportDeclarationSpecifier = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeImportSpecifier(pos, parent);
      case 1:
        return deserializeImportDefaultSpecifier(pos, parent);
      case 2:
        return deserializeImportNamespaceSpecifier(pos, parent);
      default:
        return null;
    }
  },
  deserializeImportSpecifier = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ImportSpecifier",
        imported: null,
        local: null,
        importKind: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47],
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.imported = deserializeModuleExportName((pos + 16) | 0, node);
    node.local = deserializeBindingIdentifier((pos + 72) | 0, node);
    return node;
  },
  deserializeImportDefaultSpecifier = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ImportDefaultSpecifier",
        local: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.local = deserializeBindingIdentifier((pos + 16) | 0, node);
    return node;
  },
  deserializeImportNamespaceSpecifier = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ImportNamespaceSpecifier",
        local: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.local = deserializeBindingIdentifier((pos + 16) | 0, node);
    return node;
  },
  deserializeImportAttribute = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ImportAttribute",
        key: null,
        value: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.key = deserializeImportAttributeKey((pos + 16) | 0, node);
    node.value = deserializeStringLiteral((pos + 72) | 0, node);
    return node;
  },
  deserializeImportAttributeKey = (pos, parent) => {
    switch (STATE.uint8[pos]) {
      case 0:
        return deserializeIdentifierName((pos + 8) | 0, parent);
      case 1:
        return deserializeStringLiteral((pos + 8) | 0, parent);
      default:
        return null;
    }
  },
  deserializeExportDeclaration = (pos, parent) => {
    var { int32, uint8 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ExportNamedDeclaration",
        declaration: null,
        specifiers: [],
        source: null,
        exportKind: null,
        attributes: [],
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      declaration = deserializeDeclaration((pos + 16) | 0, node);
    node.declaration = declaration;
    node.exportKind =
      uint8[(pos + 16) | 0] === 35 || uint8[(pos + 16) | 0] === 36 || declaration.declare === true
        ? "type"
        : "value";
    return node;
  },
  deserializeExportNamedDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ExportNamedDeclaration",
        declaration: null,
        specifiers: null,
        source: null,
        exportKind: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47],
        attributes: [],
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.specifiers = deserializeVecExportSpecifier((pos + 16) | 0, node);
    return node;
  },
  deserializeExportFromDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ExportNamedDeclaration",
        declaration: null,
        specifiers: null,
        source: null,
        exportKind: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47],
        attributes: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.specifiers = deserializeVecExportSpecifier((pos + 16) | 0, node);
    node.source = deserializeStringLiteral((pos + 40) | 0, node);
    var withClausePos = int32[pos32 + 22];
    node.attributes =
      withClausePos === 0 ? [] : deserializeVecImportAttribute((withClausePos + 16) | 0, node);
    return node;
  },
  deserializeExportDefaultDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ExportDefaultDeclaration",
        declaration: null,
        exportKind: "value",
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.declaration = deserializeExportDefaultDeclarationKind((pos + 16) | 0, node);
    return node;
  },
  deserializeExportAllDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ExportAllDeclaration",
        exported: null,
        source: null,
        attributes: null,
        exportKind: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47],
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.exported = deserializeOptionModuleExportName((pos + 16) | 0, node);
    node.source = deserializeStringLiteral((pos + 72) | 0, node);
    var withClausePos = int32[pos32 + 30];
    node.attributes =
      withClausePos === 0 ? [] : deserializeVecImportAttribute((withClausePos + 16) | 0, node);
    return node;
  },
  deserializeExportSpecifier = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "ExportSpecifier",
        local: null,
        exported: null,
        exportKind: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47],
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.local = deserializeModuleExportName((pos + 16) | 0, node);
    node.exported = deserializeModuleExportName((pos + 72) | 0, node);
    return node;
  },
  deserializeExportDefaultDeclarationKind = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeBooleanLiteral(pos, parent);
      case 1:
        return deserializeNullLiteral(pos, parent);
      case 2:
        return deserializeNumericLiteral(pos, parent);
      case 3:
        return deserializeBigIntLiteral(pos, parent);
      case 4:
        return deserializeRegExpLiteral(pos, parent);
      case 5:
        return deserializeStringLiteral(pos, parent);
      case 6:
        return deserializeTemplateLiteral(pos, parent);
      case 7:
        return deserializeIdentifierReference(pos, parent);
      case 8:
        return deserializeSuper(pos, parent);
      case 9:
        return deserializeArrayExpression(pos, parent);
      case 10:
        return deserializeArrowFunctionExpression(pos, parent);
      case 11:
        return deserializeAssignmentExpression(pos, parent);
      case 12:
        return deserializeAwaitExpression(pos, parent);
      case 13:
        return deserializeBinaryExpression(pos, parent);
      case 14:
        return deserializeCallExpression(pos, parent);
      case 15:
        return deserializeChainExpression(pos, parent);
      case 16:
        return deserializeClass(pos, parent);
      case 17:
        return deserializeConditionalExpression(pos, parent);
      case 18:
        return deserializeFunction(pos, parent);
      case 19:
        return deserializeImportExpression(pos, parent);
      case 20:
        return deserializeLogicalExpression(pos, parent);
      case 21:
        return deserializeNewExpression(pos, parent);
      case 22:
        return deserializeObjectExpression(pos, parent);
      case 23:
        return deserializeParenthesizedExpression(pos, parent);
      case 24:
        return deserializeSequenceExpression(pos, parent);
      case 25:
        return deserializeTaggedTemplateExpression(pos, parent);
      case 26:
        return deserializeThisExpression(pos, parent);
      case 27:
        return deserializeUnaryExpression(pos, parent);
      case 28:
        return deserializeUpdateExpression(pos, parent);
      case 29:
        return deserializeYieldExpression(pos, parent);
      case 30:
        return deserializePrivateInExpression(pos, parent);
      case 31:
        return deserializeImportMeta(pos, parent);
      case 32:
        return deserializeNewTarget(pos, parent);
      case 33:
        return deserializeJSXElement(pos, parent);
      case 34:
        return deserializeJSXFragment(pos, parent);
      case 35:
        return deserializeTSAsExpression(pos, parent);
      case 36:
        return deserializeTSSatisfiesExpression(pos, parent);
      case 37:
        return deserializeTSTypeAssertion(pos, parent);
      case 38:
        return deserializeTSNonNullExpression(pos, parent);
      case 39:
        return deserializeTSInstantiationExpression(pos, parent);
      case 40:
        return deserializeV8IntrinsicExpression(pos, parent);
      case 48:
        return deserializeComputedMemberExpression(pos, parent);
      case 49:
        return deserializeStaticMemberExpression(pos, parent);
      case 50:
        return deserializePrivateFieldExpression(pos, parent);
      case 64:
        return deserializeFunction(pos, parent);
      case 65:
        return deserializeClass(pos, parent);
      case 66:
        return deserializeTSInterfaceDeclaration(pos, parent);
      default:
        return null;
    }
  },
  deserializeModuleExportName = (pos, parent) => {
    switch (STATE.uint8[pos]) {
      case 0:
        return deserializeIdentifierName((pos + 8) | 0, parent);
      case 1:
        return deserializeIdentifierReference((pos + 8) | 0, parent);
      case 2:
        return deserializeStringLiteral((pos + 8) | 0, parent);
      default:
        return null;
    }
  },
  deserializeV8IntrinsicExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "V8IntrinsicExpression",
        name: null,
        arguments: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.name = deserializeIdentifierName((pos + 16) | 0, node);
    node.arguments = deserializeVecArgument((pos + 48) | 0, node);
    return node;
  },
  deserializeBooleanLiteral = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      value = STATE.uint8[(pos + 12) | 0] !== 0,
      start = int32[pos32],
      end = int32[pos32 + 1],
      raw = start === 0 && end === 0 ? null : value + "";
    return {
      type: "Literal",
      value,
      raw,
      start,
      end,
      range: [start, end],
      parent,
    };
  },
  deserializeNullLiteral = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start = int32[pos32],
      end = int32[pos32 + 1],
      raw = start === 0 && end === 0 ? null : "null";
    return {
      type: "Literal",
      value: null,
      raw,
      start,
      end,
      range: [start, end],
      parent,
    };
  },
  deserializeNumericLiteral = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start = int32[pos32],
      end = int32[pos32 + 1],
      node = {
        type: "Literal",
        value: STATE.float64[(pos >> 3) + 4],
        raw: null,
        start,
        end,
        range: [start, end],
        parent,
      };
    node.raw = int32[pos32 + 4] === 0 ? null : STATE.sourceText.slice(start, end);
    return node;
  },
  deserializeStringLiteral = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start = int32[pos32],
      end = int32[pos32 + 1],
      node = {
        type: "Literal",
        value: null,
        raw: null,
        start,
        end,
        range: [start, end],
        parent,
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.value =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeJSStrSlow((pos + 16) | 0);
    node.raw = int32[pos32 + 8] === 0 ? null : STATE.sourceText.slice(start, end);
    return node;
  },
  deserializeBigIntLiteral = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start = int32[pos32],
      end = int32[pos32 + 1],
      strOffset,
      bigint =
        (strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0) >= 0
          ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
          : deserializeStrSlow((pos + 16) | 0),
      value = BigInt(bigint),
      node = {
        type: "Literal",
        value,
        raw: null,
        bigint,
        start,
        end,
        range: [start, end],
        parent,
      };
    node.raw = int32[pos32 + 8] === 0 ? null : STATE.sourceText.slice(start, end);
    return node;
  },
  deserializeRegExpLiteral = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      regex = deserializeRegExp((pos + 16) | 0),
      start = int32[pos32],
      end = int32[pos32 + 1],
      value = null;
    try {
      value = new RegExp(regex.pattern, regex.flags);
    } catch {}
    var node = {
      type: "Literal",
      value,
      raw: null,
      regex,
      start,
      end,
      range: [start, end],
      parent,
    };
    node.raw = int32[pos32 + 12] === 0 ? null : STATE.sourceText.slice(start, end);
    return node;
  },
  deserializeRegExp = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      flags = deserializeRegExpFlags((pos + 24) | 0),
      node = {
        pattern: null,
        flags,
      },
      strOffset = (int32[pos32] - STATE.sourceStartPos) | 0;
    node.pattern =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 2])
        : deserializeStrSlow(pos);
    return node;
  },
  deserializeRegExpFlags = (pos) => REGEXP_FLAGS[STATE.uint8[pos]],
  deserializeJSXElement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "JSXElement",
        openingElement: null,
        children: null,
        closingElement: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      closingElement = deserializeOptionBoxJSXClosingElement((pos + 48) | 0, node),
      openingElement = deserializeJSXOpeningElement(int32[pos32 + 4], node);
    closingElement === null && (openingElement.selfClosing = true);
    node.openingElement = openingElement;
    node.children = deserializeVecJSXChild((pos + 24) | 0, node);
    node.closingElement = closingElement;
    return node;
  },
  deserializeJSXOpeningElement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "JSXOpeningElement",
        name: null,
        typeArguments: null,
        attributes: null,
        selfClosing: false,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.name = deserializeJSXElementName((pos + 16) | 0, node);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0, node);
    node.attributes = deserializeVecJSXAttributeItem((pos + 40) | 0, node);
    return node;
  },
  deserializeJSXClosingElement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "JSXClosingElement",
        name: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.name = deserializeJSXElementName((pos + 16) | 0, node);
    return node;
  },
  deserializeJSXFragment = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "JSXFragment",
        openingFragment: null,
        children: null,
        closingFragment: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.openingFragment = deserializeJSXOpeningFragment((pos + 16) | 0, node);
    node.children = deserializeVecJSXChild((pos + 32) | 0, node);
    node.closingFragment = deserializeJSXClosingFragment((pos + 56) | 0, node);
    return node;
  },
  deserializeJSXOpeningFragment = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "JSXOpeningFragment",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeJSXClosingFragment = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "JSXClosingFragment",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeJSXElementName = (enumPos, parent) => {
    var { int32 } = STATE,
      pos = int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeJSXIdentifier(pos, parent);
      case 1:
        var strOffset,
          start,
          end,
          ident = {
            type: "JSXIdentifier",
            name: null,
            start: (start = int32[pos >> 2]),
            end: (end = int32[(pos >> 2) + 1]),
            range: [start, end],
            parent,
          };
        ident.name =
          (strOffset = (int32[(pos >> 2) + 4] - STATE.sourceStartPos) | 0) >= 0
            ? STATE.sourceTextLatin.substr(strOffset, int32[(pos >> 2) + 6])
            : deserializeStrSlow((pos + 16) | 0);
        return ident;
      case 2:
        return deserializeJSXNamespacedName(pos, parent);
      case 3:
        return deserializeJSXMemberExpression(pos, parent);
      case 4:
        var start, end;
        return {
          type: "JSXIdentifier",
          name: "this",
          start: (start = int32[pos >> 2]),
          end: (end = int32[(pos >> 2) + 1]),
          range: [start, end],
          parent,
        };
      default:
        return null;
    }
  },
  deserializeJSXNamespacedName = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "JSXNamespacedName",
        namespace: null,
        name: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.namespace = deserializeJSXIdentifier((pos + 16) | 0, node);
    node.name = deserializeJSXIdentifier((pos + 48) | 0, node);
    return node;
  },
  deserializeJSXMemberExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "JSXMemberExpression",
        object: null,
        property: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.object = deserializeJSXMemberExpressionObject((pos + 16) | 0, node);
    node.property = deserializeJSXIdentifier((pos + 32) | 0, node);
    return node;
  },
  deserializeJSXMemberExpressionObject = (enumPos, parent) => {
    var { int32 } = STATE,
      pos = int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        var strOffset,
          start,
          end,
          ident = {
            type: "JSXIdentifier",
            name: null,
            start: (start = int32[pos >> 2]),
            end: (end = int32[(pos >> 2) + 1]),
            range: [start, end],
            parent,
          };
        ident.name =
          (strOffset = (int32[(pos >> 2) + 4] - STATE.sourceStartPos) | 0) >= 0
            ? STATE.sourceTextLatin.substr(strOffset, int32[(pos >> 2) + 6])
            : deserializeStrSlow((pos + 16) | 0);
        return ident;
      case 1:
        return deserializeJSXMemberExpression(pos, parent);
      case 2:
        var start, end;
        return {
          type: "JSXIdentifier",
          name: "this",
          start: (start = int32[pos >> 2]),
          end: (end = int32[(pos >> 2) + 1]),
          range: [start, end],
          parent,
        };
      default:
        return null;
    }
  },
  deserializeJSXExpressionContainer = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "JSXExpressionContainer",
        expression: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.expression = deserializeJSXExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeJSXExpression = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeBooleanLiteral(pos, parent);
      case 1:
        return deserializeNullLiteral(pos, parent);
      case 2:
        return deserializeNumericLiteral(pos, parent);
      case 3:
        return deserializeBigIntLiteral(pos, parent);
      case 4:
        return deserializeRegExpLiteral(pos, parent);
      case 5:
        return deserializeStringLiteral(pos, parent);
      case 6:
        return deserializeTemplateLiteral(pos, parent);
      case 7:
        return deserializeIdentifierReference(pos, parent);
      case 8:
        return deserializeSuper(pos, parent);
      case 9:
        return deserializeArrayExpression(pos, parent);
      case 10:
        return deserializeArrowFunctionExpression(pos, parent);
      case 11:
        return deserializeAssignmentExpression(pos, parent);
      case 12:
        return deserializeAwaitExpression(pos, parent);
      case 13:
        return deserializeBinaryExpression(pos, parent);
      case 14:
        return deserializeCallExpression(pos, parent);
      case 15:
        return deserializeChainExpression(pos, parent);
      case 16:
        return deserializeClass(pos, parent);
      case 17:
        return deserializeConditionalExpression(pos, parent);
      case 18:
        return deserializeFunction(pos, parent);
      case 19:
        return deserializeImportExpression(pos, parent);
      case 20:
        return deserializeLogicalExpression(pos, parent);
      case 21:
        return deserializeNewExpression(pos, parent);
      case 22:
        return deserializeObjectExpression(pos, parent);
      case 23:
        return deserializeParenthesizedExpression(pos, parent);
      case 24:
        return deserializeSequenceExpression(pos, parent);
      case 25:
        return deserializeTaggedTemplateExpression(pos, parent);
      case 26:
        return deserializeThisExpression(pos, parent);
      case 27:
        return deserializeUnaryExpression(pos, parent);
      case 28:
        return deserializeUpdateExpression(pos, parent);
      case 29:
        return deserializeYieldExpression(pos, parent);
      case 30:
        return deserializePrivateInExpression(pos, parent);
      case 31:
        return deserializeImportMeta(pos, parent);
      case 32:
        return deserializeNewTarget(pos, parent);
      case 33:
        return deserializeJSXElement(pos, parent);
      case 34:
        return deserializeJSXFragment(pos, parent);
      case 35:
        return deserializeTSAsExpression(pos, parent);
      case 36:
        return deserializeTSSatisfiesExpression(pos, parent);
      case 37:
        return deserializeTSTypeAssertion(pos, parent);
      case 38:
        return deserializeTSNonNullExpression(pos, parent);
      case 39:
        return deserializeTSInstantiationExpression(pos, parent);
      case 40:
        return deserializeV8IntrinsicExpression(pos, parent);
      case 48:
        return deserializeComputedMemberExpression(pos, parent);
      case 49:
        return deserializeStaticMemberExpression(pos, parent);
      case 50:
        return deserializePrivateFieldExpression(pos, parent);
      case 64:
        return deserializeJSXEmptyExpression(pos, parent);
      default:
        return null;
    }
  },
  deserializeJSXEmptyExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "JSXEmptyExpression",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeJSXAttributeItem = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeJSXAttribute(pos, parent);
      case 1:
        return deserializeJSXSpreadAttribute(pos, parent);
      default:
        return null;
    }
  },
  deserializeJSXAttribute = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "JSXAttribute",
        name: null,
        value: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.name = deserializeJSXAttributeName((pos + 16) | 0, node);
    node.value = deserializeOptionJSXAttributeValue((pos + 32) | 0, node);
    return node;
  },
  deserializeJSXSpreadAttribute = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "JSXSpreadAttribute",
        argument: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.argument = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeJSXAttributeName = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeJSXIdentifier(pos, parent);
      case 1:
        return deserializeJSXNamespacedName(pos, parent);
      default:
        return null;
    }
  },
  deserializeJSXAttributeValue = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeStringLiteral(pos, parent);
      case 1:
        return deserializeJSXExpressionContainer(pos, parent);
      case 2:
        return deserializeJSXElement(pos, parent);
      case 3:
        return deserializeJSXFragment(pos, parent);
      default:
        return null;
    }
  },
  deserializeJSXIdentifier = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "JSXIdentifier",
        name: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.name =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    return node;
  },
  deserializeJSXChild = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeJSXText(pos, parent);
      case 1:
        return deserializeJSXElement(pos, parent);
      case 2:
        return deserializeJSXFragment(pos, parent);
      case 3:
        return deserializeJSXExpressionContainer(pos, parent);
      case 4:
        return deserializeJSXSpreadChild(pos, parent);
      default:
        return null;
    }
  },
  deserializeJSXSpreadChild = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "JSXSpreadChild",
        expression: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.expression = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeJSXText = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start = int32[pos32],
      end = int32[pos32 + 1],
      node = {
        type: "JSXText",
        value: null,
        raw: null,
        start,
        end,
        range: [start, end],
        parent,
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.value =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    node.raw = int32[pos32 + 8] === 0 ? null : STATE.sourceText.slice(start, end);
    return node;
  },
  deserializeTSThisParameter = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "Identifier",
        decorators: [],
        name: "this",
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation((pos + 24) | 0, node);
    return node;
  },
  deserializeTSEnumDeclaration = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSEnumDeclaration",
        id: null,
        body: null,
        const: uint8[(pos + 12) | 0] !== 0,
        declare: uint8[(pos + 13) | 0] !== 0,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.id = deserializeBindingIdentifier((pos + 16) | 0, node);
    node.body = deserializeTSEnumBody((pos + 48) | 0, node);
    return node;
  },
  deserializeTSEnumBody = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSEnumBody",
        members: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.members = deserializeVecTSEnumMember((pos + 16) | 0, node);
    return node;
  },
  deserializeTSEnumMember = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSEnumMember",
        id: null,
        initializer: null,
        computed: STATE.uint8[(pos + 16) | 0] >= 2,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.id = deserializeTSEnumMemberName((pos + 16) | 0, node);
    node.initializer = deserializeOptionExpression((pos + 32) | 0, node);
    return node;
  },
  deserializeTSEnumMemberName = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeIdentifierName(pos, parent);
      case 1:
      case 2:
        return deserializeStringLiteral(pos, parent);
      case 3:
        return deserializeTemplateLiteral(pos, parent);
      default:
        return null;
    }
  },
  deserializeTSTypeAnnotation = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSTypeAnnotation",
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.typeAnnotation = deserializeTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeTSLiteralType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSLiteralType",
        literal: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.literal = deserializeTSLiteral((pos + 16) | 0, node);
    return node;
  },
  deserializeTSLiteral = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeBooleanLiteral(pos, parent);
      case 1:
        return deserializeNumericLiteral(pos, parent);
      case 2:
        return deserializeBigIntLiteral(pos, parent);
      case 3:
        return deserializeStringLiteral(pos, parent);
      case 4:
        return deserializeTemplateLiteral(pos, parent);
      case 5:
        return deserializeUnaryExpression(pos, parent);
      default:
        return null;
    }
  },
  deserializeTSType = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeTSAnyKeyword(pos, parent);
      case 1:
        return deserializeTSBigIntKeyword(pos, parent);
      case 2:
        return deserializeTSBooleanKeyword(pos, parent);
      case 3:
        return deserializeTSIntrinsicKeyword(pos, parent);
      case 4:
        return deserializeTSNeverKeyword(pos, parent);
      case 5:
        return deserializeTSNullKeyword(pos, parent);
      case 6:
        return deserializeTSNumberKeyword(pos, parent);
      case 7:
        return deserializeTSObjectKeyword(pos, parent);
      case 8:
        return deserializeTSStringKeyword(pos, parent);
      case 9:
        return deserializeTSSymbolKeyword(pos, parent);
      case 10:
        return deserializeTSThisType(pos, parent);
      case 11:
        return deserializeTSUndefinedKeyword(pos, parent);
      case 12:
        return deserializeTSUnknownKeyword(pos, parent);
      case 13:
        return deserializeTSVoidKeyword(pos, parent);
      case 14:
        return deserializeTSArrayType(pos, parent);
      case 15:
        return deserializeTSConditionalType(pos, parent);
      case 16:
        return deserializeTSConstructorType(pos, parent);
      case 17:
        return deserializeTSFunctionType(pos, parent);
      case 18:
        return deserializeTSImportType(pos, parent);
      case 19:
        return deserializeTSIndexedAccessType(pos, parent);
      case 20:
        return deserializeTSInferType(pos, parent);
      case 21:
        return deserializeTSIntersectionType(pos, parent);
      case 22:
        return deserializeTSLiteralType(pos, parent);
      case 23:
        return deserializeTSMappedType(pos, parent);
      case 24:
        return deserializeTSNamedTupleMember(pos, parent);
      case 26:
        return deserializeTSTemplateLiteralType(pos, parent);
      case 27:
        return deserializeTSTupleType(pos, parent);
      case 28:
        return deserializeTSTypeLiteral(pos, parent);
      case 29:
        return deserializeTSTypeOperator(pos, parent);
      case 30:
        return deserializeTSTypePredicate(pos, parent);
      case 31:
        return deserializeTSTypeQuery(pos, parent);
      case 32:
        return deserializeTSTypeReference(pos, parent);
      case 33:
        return deserializeTSUnionType(pos, parent);
      case 34:
        return deserializeTSParenthesizedType(pos, parent);
      case 35:
        return deserializeJSDocNullableType(pos, parent);
      case 36:
        return deserializeJSDocNonNullableType(pos, parent);
      case 37:
        return deserializeJSDocUnknownType(pos, parent);
      default:
        return null;
    }
  },
  deserializeTSConditionalType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSConditionalType",
        checkType: null,
        extendsType: null,
        trueType: null,
        falseType: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.checkType = deserializeTSType((pos + 16) | 0, node);
    node.extendsType = deserializeTSType((pos + 32) | 0, node);
    node.trueType = deserializeTSType((pos + 48) | 0, node);
    node.falseType = deserializeTSType((pos + 64) | 0, node);
    return node;
  },
  deserializeTSUnionType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSUnionType",
        types: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.types = deserializeVecTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeTSIntersectionType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSIntersectionType",
        types: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.types = deserializeVecTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeTSParenthesizedType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSParenthesizedType",
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.typeAnnotation = deserializeTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeTSTypeOperator = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSTypeOperator",
        operator: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 31],
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.typeAnnotation = deserializeTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeTSArrayType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSArrayType",
        elementType: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.elementType = deserializeTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeTSIndexedAccessType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSIndexedAccessType",
        objectType: null,
        indexType: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.objectType = deserializeTSType((pos + 16) | 0, node);
    node.indexType = deserializeTSType((pos + 32) | 0, node);
    return node;
  },
  deserializeTSTupleType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSTupleType",
        elementTypes: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.elementTypes = deserializeVecTSTupleElement((pos + 16) | 0, node);
    return node;
  },
  deserializeTSNamedTupleMember = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSNamedTupleMember",
        label: null,
        elementType: null,
        optional: STATE.uint8[(pos + 12) | 0] !== 0,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.label = deserializeIdentifierName((pos + 16) | 0, node);
    node.elementType = deserializeTSTupleElement((pos + 48) | 0, node);
    return node;
  },
  deserializeTSOptionalType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSOptionalType",
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.typeAnnotation = deserializeTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeTSRestType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSRestType",
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.typeAnnotation = deserializeTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeTSTupleElement = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeTSAnyKeyword(pos, parent);
      case 1:
        return deserializeTSBigIntKeyword(pos, parent);
      case 2:
        return deserializeTSBooleanKeyword(pos, parent);
      case 3:
        return deserializeTSIntrinsicKeyword(pos, parent);
      case 4:
        return deserializeTSNeverKeyword(pos, parent);
      case 5:
        return deserializeTSNullKeyword(pos, parent);
      case 6:
        return deserializeTSNumberKeyword(pos, parent);
      case 7:
        return deserializeTSObjectKeyword(pos, parent);
      case 8:
        return deserializeTSStringKeyword(pos, parent);
      case 9:
        return deserializeTSSymbolKeyword(pos, parent);
      case 10:
        return deserializeTSThisType(pos, parent);
      case 11:
        return deserializeTSUndefinedKeyword(pos, parent);
      case 12:
        return deserializeTSUnknownKeyword(pos, parent);
      case 13:
        return deserializeTSVoidKeyword(pos, parent);
      case 14:
        return deserializeTSArrayType(pos, parent);
      case 15:
        return deserializeTSConditionalType(pos, parent);
      case 16:
        return deserializeTSConstructorType(pos, parent);
      case 17:
        return deserializeTSFunctionType(pos, parent);
      case 18:
        return deserializeTSImportType(pos, parent);
      case 19:
        return deserializeTSIndexedAccessType(pos, parent);
      case 20:
        return deserializeTSInferType(pos, parent);
      case 21:
        return deserializeTSIntersectionType(pos, parent);
      case 22:
        return deserializeTSLiteralType(pos, parent);
      case 23:
        return deserializeTSMappedType(pos, parent);
      case 24:
        return deserializeTSNamedTupleMember(pos, parent);
      case 26:
        return deserializeTSTemplateLiteralType(pos, parent);
      case 27:
        return deserializeTSTupleType(pos, parent);
      case 28:
        return deserializeTSTypeLiteral(pos, parent);
      case 29:
        return deserializeTSTypeOperator(pos, parent);
      case 30:
        return deserializeTSTypePredicate(pos, parent);
      case 31:
        return deserializeTSTypeQuery(pos, parent);
      case 32:
        return deserializeTSTypeReference(pos, parent);
      case 33:
        return deserializeTSUnionType(pos, parent);
      case 34:
        return deserializeTSParenthesizedType(pos, parent);
      case 35:
        return deserializeJSDocNullableType(pos, parent);
      case 36:
        return deserializeJSDocNonNullableType(pos, parent);
      case 37:
        return deserializeJSDocUnknownType(pos, parent);
      case 64:
        return deserializeTSOptionalType(pos, parent);
      case 65:
        return deserializeTSRestType(pos, parent);
      default:
        return null;
    }
  },
  deserializeTSAnyKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "TSAnyKeyword",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeTSStringKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "TSStringKeyword",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeTSBooleanKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "TSBooleanKeyword",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeTSNumberKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "TSNumberKeyword",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeTSNeverKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "TSNeverKeyword",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeTSIntrinsicKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "TSIntrinsicKeyword",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeTSUnknownKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "TSUnknownKeyword",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeTSNullKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "TSNullKeyword",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeTSUndefinedKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "TSUndefinedKeyword",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeTSVoidKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "TSVoidKeyword",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeTSSymbolKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "TSSymbolKeyword",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeTSThisType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "TSThisType",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeTSObjectKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "TSObjectKeyword",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeTSBigIntKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "TSBigIntKeyword",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeTSTypeReference = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSTypeReference",
        typeName: null,
        typeArguments: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.typeName = deserializeTSTypeName((pos + 16) | 0, node);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0, node);
    return node;
  },
  deserializeTSTypeName = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeIdentifierReference(pos, parent);
      case 1:
        return deserializeTSQualifiedName(pos, parent);
      case 2:
        return deserializeThisExpression(pos, parent);
      default:
        return null;
    }
  },
  deserializeTSQualifiedName = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSQualifiedName",
        left: null,
        right: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.left = deserializeTSTypeName((pos + 16) | 0, node);
    node.right = deserializeIdentifierName((pos + 32) | 0, node);
    return node;
  },
  deserializeTSTypeParameterInstantiation = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSTypeParameterInstantiation",
        params: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.params = deserializeVecTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeTSTypeParameter = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSTypeParameter",
        name: null,
        constraint: null,
        default: null,
        in: uint8[(pos + 12) | 0] !== 0,
        out: uint8[(pos + 13) | 0] !== 0,
        const: uint8[(pos + 14) | 0] !== 0,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.name = deserializeBindingIdentifier((pos + 16) | 0, node);
    node.constraint = deserializeOptionTSType((pos + 48) | 0, node);
    node.default = deserializeOptionTSType((pos + 64) | 0, node);
    return node;
  },
  deserializeTSTypeParameterDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSTypeParameterDeclaration",
        params: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.params = deserializeVecTSTypeParameter((pos + 16) | 0, node);
    return node;
  },
  deserializeTSTypeAliasDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSTypeAliasDeclaration",
        id: null,
        typeParameters: null,
        typeAnnotation: null,
        declare: STATE.uint8[(pos + 72) | 0] !== 0,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.id = deserializeBindingIdentifier((pos + 16) | 0, node);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 48) | 0, node);
    node.typeAnnotation = deserializeTSType((pos + 56) | 0, node);
    return node;
  },
  deserializeTSClassImplements = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSClassImplements",
        expression: null,
        typeArguments: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      expression = deserializeTSTypeName((pos + 16) | 0, node);
    if (STATE.uint8[(pos + 16) | 0] === 1) {
      var object = expression.left,
        { right } = expression,
        // Not called `start` and `end`, as the struct's deserializer has vars of those names
        memberStart,
        memberEnd,
        previous = (expression = {
          type: "MemberExpression",
          object,
          property: right,
          optional: false,
          computed: false,
          start: (memberStart = expression.start),
          end: (memberEnd = expression.end),
          range: [memberStart, memberEnd],
          parent: node,
        }),
        left;
      right.parent = previous;
      for (;;) {
        if (object.type !== "TSQualifiedName") {
          object.parent = previous;
          break;
        }
        left = object.left;
        right = object.right;
        previous = previous.object = {
          type: "MemberExpression",
          object: left,
          property: right,
          optional: false,
          computed: false,
          start: (memberStart = object.start),
          end: (memberEnd = object.end),
          range: [memberStart, memberEnd],
          parent: previous,
        };
        right.parent = previous;
        object = left;
      }
    }
    node.expression = expression;
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0, node);
    return node;
  },
  deserializeTSInterfaceDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSInterfaceDeclaration",
        id: null,
        typeParameters: null,
        extends: null,
        body: null,
        declare: STATE.uint8[(pos + 88) | 0] !== 0,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.id = deserializeBindingIdentifier((pos + 16) | 0, node);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 48) | 0, node);
    node.extends = deserializeVecTSInterfaceHeritage((pos + 56) | 0, node);
    node.body = deserializeTSInterfaceBody(int32[pos32 + 20], node);
    return node;
  },
  deserializeTSInterfaceBody = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSInterfaceBody",
        body: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.body = deserializeVecTSSignature((pos + 16) | 0, node);
    return node;
  },
  deserializeTSPropertySignature = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSPropertySignature",
        computed: uint8[(pos + 16) | 0] < 64,
        optional: uint8[(pos + 12) | 0] !== 0,
        readonly: uint8[(pos + 13) | 0] !== 0,
        key: null,
        typeAnnotation: null,
        accessibility: null,
        static: false,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.key = deserializePropertyKey((pos + 16) | 0, node);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation((pos + 32) | 0, node);
    return node;
  },
  deserializeTSSignature = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeTSIndexSignature(pos, parent);
      case 1:
        return deserializeTSPropertySignature(pos, parent);
      case 2:
        return deserializeTSCallSignatureDeclaration(pos, parent);
      case 3:
        return deserializeTSConstructSignatureDeclaration(pos, parent);
      case 4:
        return deserializeTSMethodSignature(pos, parent);
      default:
        return null;
    }
  },
  deserializeTSIndexSignature = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSIndexSignature",
        parameters: null,
        typeAnnotation: null,
        readonly: uint8[(pos + 12) | 0] !== 0,
        static: uint8[(pos + 13) | 0] !== 0,
        accessibility: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.parameters = [deserializeTSIndexSignatureName((pos + 16) | 0, node)];
    node.typeAnnotation = deserializeTSTypeAnnotation(int32[pos32 + 14], node);
    return node;
  },
  deserializeTSCallSignatureDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSCallSignatureDeclaration",
        typeParameters: null,
        params: null,
        returnType: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 16) | 0, node);
    var params = deserializeFormalParameters(int32[pos32 + 8], node),
      // This is an `Option<Box<TSThisParameter>>`. 0 means `None`.
      thisParamPtr = int32[pos32 + 6];
    thisParamPtr !== 0 && params.unshift(deserializeTSThisParameter(thisParamPtr, node));
    node.params = params;
    node.returnType = deserializeOptionBoxTSTypeAnnotation((pos + 40) | 0, node);
    return node;
  },
  deserializeTSMethodSignature = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSMethodSignature",
        key: null,
        computed: uint8[(pos + 16) | 0] < 64,
        optional: uint8[(pos + 64) | 0] !== 0,
        kind: ENUM_PAYLOADS[uint8[(pos + 65) | 0] + 38],
        typeParameters: null,
        params: null,
        returnType: null,
        accessibility: null,
        readonly: false,
        static: false,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.key = deserializePropertyKey((pos + 16) | 0, node);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 32) | 0, node);
    var params = deserializeFormalParameters(int32[pos32 + 12], node),
      // This is an `Option<Box<TSThisParameter>>`. 0 means `None`.
      thisParamPtr = int32[pos32 + 10];
    thisParamPtr !== 0 && params.unshift(deserializeTSThisParameter(thisParamPtr, node));
    node.params = params;
    node.returnType = deserializeOptionBoxTSTypeAnnotation((pos + 56) | 0, node);
    return node;
  },
  deserializeTSConstructSignatureDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSConstructSignatureDeclaration",
        typeParameters: null,
        params: null,
        returnType: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 16) | 0, node);
    node.params = deserializeFormalParameters(int32[pos32 + 6], node);
    node.returnType = deserializeOptionBoxTSTypeAnnotation((pos + 32) | 0, node);
    return node;
  },
  deserializeTSIndexSignatureName = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "Identifier",
        decorators: [],
        name: null,
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.name =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    node.typeAnnotation = deserializeTSTypeAnnotation(int32[pos32 + 8], node);
    return node;
  },
  deserializeTSInterfaceHeritage = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSInterfaceHeritage",
        expression: null,
        typeArguments: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      expression = deserializeTSTypeName((pos + 16) | 0, node);
    if (STATE.uint8[(pos + 16) | 0] === 1) {
      var object = expression.left,
        { right } = expression,
        // Not called `start` and `end`, as the struct's deserializer has vars of those names
        memberStart,
        memberEnd,
        previous = (expression = {
          type: "MemberExpression",
          object,
          property: right,
          optional: false,
          computed: false,
          start: (memberStart = expression.start),
          end: (memberEnd = expression.end),
          range: [memberStart, memberEnd],
          parent: node,
        }),
        left;
      right.parent = previous;
      for (;;) {
        if (object.type !== "TSQualifiedName") {
          object.parent = previous;
          break;
        }
        left = object.left;
        right = object.right;
        previous = previous.object = {
          type: "MemberExpression",
          object: left,
          property: right,
          optional: false,
          computed: false,
          start: (memberStart = object.start),
          end: (memberEnd = object.end),
          range: [memberStart, memberEnd],
          parent: previous,
        };
        right.parent = previous;
        object = left;
      }
    }
    node.expression = expression;
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0, node);
    return node;
  },
  deserializeTSTypePredicate = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSTypePredicate",
        parameterName: null,
        asserts: STATE.uint8[(pos + 12) | 0] !== 0,
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.parameterName = deserializeTSTypePredicateName((pos + 16) | 0, node);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation((pos + 32) | 0, node);
    return node;
  },
  deserializeTSTypePredicateName = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeIdentifierName(pos, parent);
      case 1:
        return deserializeTSThisType(pos, parent);
      default:
        return null;
    }
  },
  deserializeTSExternalModuleDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start = int32[pos32],
      end = int32[pos32 + 1],
      declare = STATE.uint8[(pos + 80) | 0] !== 0,
      id = deserializeStringLiteral((pos + 16) | 0, parent),
      withClausePos = int32[pos32 + 16],
      attributes =
        withClausePos === 0
          ? null
          : deserializeVecImportAttribute((withClausePos + 16) | 0, parent),
      body = deserializeOptionBoxTSModuleBlock((pos + 72) | 0, parent),
      // `attributes` and `body` fields are only present if they're not `null`.
      // Create object with one of several object literals, rather than spreading the fields into it,
      // because spread is slow. `attributes` are very rare, so that case does spread `body`.
      node =
        attributes === null
          ? body === null
            ? {
                type: "TSModuleDeclaration",
                id,
                kind: "module",
                declare,
                global: false,
                start,
                end,
                range: [start, end],
                parent,
              }
            : {
                type: "TSModuleDeclaration",
                id,
                body,
                kind: "module",
                declare,
                global: false,
                start,
                end,
                range: [start, end],
                parent,
              }
          : {
              type: "TSModuleDeclaration",
              id,
              attributes,
              ...(body !== null && { body }),
              kind: "module",
              declare,
              global: false,
              start,
              end,
              range: [start, end],
              parent,
            };
    id.parent = node;
    if (attributes !== null) for (var attribute of attributes) attribute.parent = node;
    body !== null && (body.parent = node);
    return node;
  },
  deserializeTSNamespaceDeclaration = (pos, parent) => {
    var { int32, uint8 } = STATE,
      pos32 = pos >> 2,
      start = int32[pos32],
      end = int32[pos32 + 1],
      declare = uint8[(pos + 65) | 0] !== 0,
      // `id` and `body` are deserialized before creating the node, so the node can't be passed
      // to their deserializers as `parent`. Their `parent` is set afterwards instead.
      body = deserializeTSNamespaceDeclarationBody((pos + 48) | 0, parent),
      id = deserializeBindingIdentifier((pos + 16) | 0, parent),
      node;
    if (uint8[(pos + 48) | 0] === 1) {
      node = {
        type: "TSModuleDeclaration",
        id,
        body,
        kind: ENUM_PAYLOADS[uint8[(pos + 64) | 0] + 41],
        declare,
        global: false,
        start,
        end,
        range: [start, end],
        parent,
      };
      id.parent = body.parent = node;
    } else {
      // Nested namespace e.g. `namespace X.Y {}`
      node = {
        type: "TSModuleDeclaration",
        id: null,
        body: null,
        kind: ENUM_PAYLOADS[uint8[(pos + 64) | 0] + 41],
        declare,
        global: false,
        start,
        end,
        range: [start, end],
        parent,
      };
      var innerId = body.id;
      if (innerId.type === "Identifier") {
        var outerId = (node.id = {
          type: "TSQualifiedName",
          left: id,
          right: innerId,
          // Only store `start` and `end` if they're needed for `range`
          start: (start = id.start),
          end: (end = innerId.end),
          range: [start, end],
          parent: node,
        });
        id.parent = innerId.parent = outerId;
      } else {
        // Replace `left` of innermost `TSQualifiedName` with a nested `TSQualifiedName` with
        // `id` of this namespace on left, and previous `left` on right.
        node.id = innerId;
        innerId.parent = node;
        start = id.start;
        for (;;) {
          innerId.start = innerId.range[0] = start;
          if (innerId.left.type === "Identifier") break;
          innerId = innerId.left;
        }
        var right = innerId.left;
        id.parent =
          right.parent =
          innerId.left =
            {
              type: "TSQualifiedName",
              left: id,
              right,
              start,
              // Only store `end` if it's needed for `range`
              end: (end = right.end),
              range: [start, end],
              parent: innerId,
            };
      }
      body = body.body;
      node.body = body;
      body.parent = node;
    }
    return node;
  },
  deserializeTSNamespaceDeclarationBody = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeTSNamespaceDeclaration(pos, parent);
      case 1:
        return deserializeTSModuleBlock(pos, parent);
      default:
        return null;
    }
  },
  deserializeTSGlobalDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSModuleDeclaration",
        id: null,
        body: null,
        kind: "global",
        declare: STATE.uint8[(pos + 88) | 0] !== 0,
        global: true,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      },
      keywordStart,
      keywordEnd;
    node.id = {
      type: "Identifier",
      decorators: [],
      name: "global",
      optional: false,
      typeAnnotation: null,
      start: (keywordStart = int32[pos32 + 4]),
      end: (keywordEnd = int32[pos32 + 5]),
      range: [keywordStart, keywordEnd],
      parent: node,
    };
    node.body = deserializeTSModuleBlock((pos + 24) | 0, node);
    return node;
  },
  deserializeTSModuleBlock = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSModuleBlock",
        body: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.body =
      int32[pos32 + 6] === 0
        ? deserializeVecStatement((pos + 40) | 0, node)
        : deserializeVecStatement(
            (pos + 40) | 0,
            node,
            deserializeVecDirective((pos + 16) | 0, node),
          );
    return node;
  },
  deserializeTSTypeLiteral = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSTypeLiteral",
        members: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.members = deserializeVecTSSignature((pos + 16) | 0, node);
    return node;
  },
  deserializeTSInferType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSInferType",
        typeParameter: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.typeParameter = deserializeTSTypeParameter(int32[pos32 + 4], node);
    return node;
  },
  deserializeTSTypeQuery = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSTypeQuery",
        exprName: null,
        typeArguments: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.exprName = deserializeTSTypeQueryExprName((pos + 16) | 0, node);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0, node);
    return node;
  },
  deserializeTSTypeQueryExprName = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeIdentifierReference(pos, parent);
      case 1:
        return deserializeTSQualifiedName(pos, parent);
      case 2:
        return deserializeThisExpression(pos, parent);
      case 3:
        return deserializeTSImportType(pos, parent);
      default:
        return null;
    }
  },
  deserializeTSImportType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSImportType",
        source: null,
        options: null,
        qualifier: null,
        typeArguments: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.source = deserializeStringLiteral((pos + 16) | 0, node);
    node.options = deserializeOptionBoxObjectExpression((pos + 64) | 0, node);
    node.qualifier = deserializeOptionTSImportTypeQualifier((pos + 72) | 0, node);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 88) | 0, node);
    return node;
  },
  deserializeTSImportTypeQualifier = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeIdentifierName(pos, parent);
      case 1:
        return deserializeTSImportTypeQualifiedName(pos, parent);
      default:
        return null;
    }
  },
  deserializeTSImportTypeQualifiedName = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSQualifiedName",
        left: null,
        right: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.left = deserializeTSImportTypeQualifier((pos + 16) | 0, node);
    node.right = deserializeIdentifierName((pos + 32) | 0, node);
    return node;
  },
  deserializeTSFunctionType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSFunctionType",
        typeParameters: null,
        params: null,
        returnType: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 16) | 0, node);
    var params = deserializeFormalParameters(int32[pos32 + 8], node),
      // This is an `Option<Box<TSThisParameter>>`. 0 means `None`.
      thisParamPtr = int32[pos32 + 6];
    thisParamPtr !== 0 && params.unshift(deserializeTSThisParameter(thisParamPtr, node));
    node.params = params;
    node.returnType = deserializeTSTypeAnnotation(int32[pos32 + 10], node);
    return node;
  },
  deserializeTSConstructorType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSConstructorType",
        abstract: STATE.uint8[(pos + 40) | 0] !== 0,
        typeParameters: null,
        params: null,
        returnType: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 16) | 0, node);
    node.params = deserializeFormalParameters(int32[pos32 + 6], node);
    node.returnType = deserializeTSTypeAnnotation(int32[pos32 + 8], node);
    return node;
  },
  deserializeTSMappedType = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      optional = ENUM_PAYLOADS[(uint8[(pos + 96) | 0] & 3) + 43];
    optional === null && (optional = false);
    var node = {
      type: "TSMappedType",
      key: null,
      constraint: null,
      nameType: null,
      typeAnnotation: null,
      optional,
      readonly: ENUM_PAYLOADS[(uint8[(pos + 97) | 0] & 3) + 43],
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
    node.key = deserializeBindingIdentifier((pos + 16) | 0, node);
    node.constraint = deserializeTSType((pos + 48) | 0, node);
    node.nameType = deserializeOptionTSType((pos + 64) | 0, node);
    node.typeAnnotation = deserializeOptionTSType((pos + 80) | 0, node);
    return node;
  },
  deserializeTSTemplateLiteralType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSTemplateLiteralType",
        quasis: null,
        types: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.quasis = deserializeVecTemplateElement((pos + 16) | 0, node);
    node.types = deserializeVecTSType((pos + 40) | 0, node);
    return node;
  },
  deserializeTSAsExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSAsExpression",
        expression: null,
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.expression = deserializeExpression((pos + 16) | 0, node);
    node.typeAnnotation = deserializeTSType((pos + 32) | 0, node);
    return node;
  },
  deserializeTSSatisfiesExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSSatisfiesExpression",
        expression: null,
        typeAnnotation: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.expression = deserializeExpression((pos + 16) | 0, node);
    node.typeAnnotation = deserializeTSType((pos + 32) | 0, node);
    return node;
  },
  deserializeTSTypeAssertion = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSTypeAssertion",
        typeAnnotation: null,
        expression: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.typeAnnotation = deserializeTSType((pos + 16) | 0, node);
    node.expression = deserializeExpression((pos + 32) | 0, node);
    return node;
  },
  deserializeTSImportEqualsDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSImportEqualsDeclaration",
        id: null,
        moduleReference: null,
        importKind: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47],
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.id = deserializeBindingIdentifier((pos + 16) | 0, node);
    node.moduleReference = deserializeTSModuleReference((pos + 48) | 0, node);
    return node;
  },
  deserializeTSModuleReference = (enumPos, parent) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeTSExternalModuleReference(pos, parent);
      case 1:
        return deserializeIdentifierReference(pos, parent);
      case 2:
        return deserializeTSQualifiedName(pos, parent);
      default:
        return null;
    }
  },
  deserializeTSExternalModuleReference = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSExternalModuleReference",
        expression: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.expression = deserializeStringLiteral((pos + 16) | 0, node);
    return node;
  },
  deserializeTSNonNullExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSNonNullExpression",
        expression: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.expression = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeDecorator = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "Decorator",
        expression: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.expression = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeTSExportAssignment = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSExportAssignment",
        expression: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.expression = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeTSNamespaceExportDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSNamespaceExportDeclaration",
        id: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.id = deserializeIdentifierName((pos + 16) | 0, node);
    return node;
  },
  deserializeTSInstantiationExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSInstantiationExpression",
        expression: null,
        typeArguments: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.expression = deserializeExpression((pos + 16) | 0, node);
    node.typeArguments = deserializeTSTypeParameterInstantiation(int32[pos32 + 8], node);
    return node;
  },
  deserializeJSDocNullableType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSJSDocNullableType",
        typeAnnotation: null,
        postfix: STATE.uint8[(pos + 12) | 0] !== 0,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.typeAnnotation = deserializeTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeJSDocNonNullableType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        type: "TSJSDocNonNullableType",
        typeAnnotation: null,
        postfix: STATE.uint8[(pos + 12) | 0] !== 0,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
        parent,
      };
    node.typeAnnotation = deserializeTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeJSDocUnknownType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end;
    return {
      type: "TSJSDocUnknownType",
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
      parent,
    };
  },
  deserializeComment = (pos) => {
    var { int32, uint8 } = STATE,
      pos32 = pos >> 2,
      start = int32[pos32],
      end = int32[pos32 + 1],
      // Trim the delimiters. Opening delimiter is 2 bytes (`//` or `/*`), except in HTML
      // comments, whose discriminants equal their delimiter lengths (3 for `-->`, 4 for `<!--`).
      // Closing delimiter is 2 bytes (`*/`) for block comments (discriminants 1 and 2), else 0.
      // `(kind + 1) & 2` is 2 for 1 and 2, and 0 for 0, 3 and 4. It avoids a branch, which
      // would be unpredictable, as files often contain both line and block comments.
      kind = uint8[(pos + 17) | 0];
    return {
      type: ENUM_PAYLOADS[uint8[(pos + 17) | 0] + 49],
      value: STATE.sourceText.slice(
        (start + (kind < 3 ? 2 : kind)) | 0,
        (end - ((kind + 1) & 2)) | 0,
      ),
      start,
      end,
      range: [start, end],
    };
  },
  deserializeSpan = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeNameSpan = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        value: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
      },
      strOffset = (int32[pos32 + 2] - STATE.sourceStartPos) | 0;
    node.value =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 4])
        : deserializeStrSlow((pos + 8) | 0);
    return node;
  },
  deserializeImportEntry = (pos) => {
    var importName = deserializeImportImportName((pos + 32) | 0),
      localName = deserializeNameSpan((pos + 64) | 0);
    return {
      importName,
      localName,
      isType: STATE.uint8[(pos + 88) | 0] !== 0,
    };
  },
  deserializeImportImportName = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    switch (STATE.uint8[pos]) {
      case 0:
        var strOffset,
          start,
          end,
          value = {
            kind: "Name",
            name: null,
            start: (start = int32[pos32 + 2]),
            end: (end = int32[pos32 + 3]),
            range: [start, end],
          };
        value.name =
          (strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0) >= 0
            ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
            : deserializeStrSlow((pos + 16) | 0);
        return value;
      case 1:
        return {
          kind: "NamespaceObject",
          name: null,
          start: null,
          end: null,
          range: [null, null],
        };
      case 2:
        var start, end;
        return {
          kind: "Default",
          name: null,
          start: (start = int32[pos32 + 2]),
          end: (end = int32[pos32 + 3]),
          range: [start, end],
        };
      case 3:
        var start, end;
        return {
          kind: "Source",
          name: null,
          start: (start = int32[pos32 + 2]),
          end: (end = int32[pos32 + 3]),
          range: [start, end],
        };
      default:
        return null;
    }
  },
  deserializeExportEntry = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      moduleRequest = deserializeOptionNameSpan((pos + 16) | 0),
      importName = deserializeExportImportName((pos + 40) | 0),
      exportName = deserializeExportExportName((pos + 72) | 0),
      localName = deserializeExportLocalName((pos + 104) | 0);
    return {
      moduleRequest,
      importName,
      exportName,
      localName,
      isType: STATE.uint8[(pos + 136) | 0] !== 0,
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
    };
  },
  deserializeExportImportName = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    switch (STATE.uint8[pos]) {
      case 0:
        var strOffset,
          start,
          end,
          value = {
            kind: "Name",
            name: null,
            start: (start = int32[pos32 + 2]),
            end: (end = int32[pos32 + 3]),
            range: [start, end],
          };
        value.name =
          (strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0) >= 0
            ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
            : deserializeStrSlow((pos + 16) | 0);
        return value;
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
        var start, end;
        return {
          kind: "Source",
          name: null,
          start: (start = int32[pos32 + 2]),
          end: (end = int32[pos32 + 3]),
          range: [start, end],
        };
      default:
        return null;
    }
  },
  deserializeExportExportName = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    switch (STATE.uint8[pos]) {
      case 0:
        var strOffset,
          start,
          end,
          value = {
            kind: "Name",
            name: null,
            start: (start = int32[pos32 + 2]),
            end: (end = int32[pos32 + 3]),
            range: [start, end],
          };
        value.name =
          (strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0) >= 0
            ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
            : deserializeStrSlow((pos + 16) | 0);
        return value;
      case 1:
        var start, end;
        return {
          kind: "Default",
          name: null,
          start: (start = int32[pos32 + 2]),
          end: (end = int32[pos32 + 3]),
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
    var { int32, sourceStartPos, sourceTextLatin } = STATE,
      pos32 = pos >> 2;
    switch (STATE.uint8[pos]) {
      case 0:
        var strOffset,
          start,
          end,
          value = {
            kind: "Name",
            name: null,
            start: (start = int32[pos32 + 2]),
            end: (end = int32[pos32 + 3]),
            range: [start, end],
          };
        value.name =
          (strOffset = (int32[pos32 + 4] - sourceStartPos) | 0) >= 0
            ? sourceTextLatin.substr(strOffset, int32[pos32 + 6])
            : deserializeStrSlow((pos + 16) | 0);
        return value;
      case 1:
        var strOffset,
          start,
          end,
          value = {
            kind: "Default",
            name: null,
            start: (start = int32[pos32 + 2]),
            end: (end = int32[pos32 + 3]),
            range: [start, end],
          };
        value.name =
          (strOffset = (int32[pos32 + 4] - sourceStartPos) | 0) >= 0
            ? sourceTextLatin.substr(strOffset, int32[pos32 + 6])
            : deserializeStrSlow((pos + 16) | 0);
        return value;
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
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      moduleRequest = deserializeSpan((pos + 8) | 0);
    return {
      moduleRequest,
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
    };
  },
  deserializeRawTransferData = (pos) => {
    var program = deserializeProgram(pos),
      comments = deserializeVecComment((pos + 152) | 0),
      module = deserializeEcmaScriptModule((pos + 176) | 0),
      errors = deserializeVecError((pos + 280) | 0);
    return {
      program,
      comments,
      module,
      errors,
    };
  },
  deserializeError = (pos) => {
    var { int32, sourceStartPos, sourceTextLatin } = STATE,
      pos32 = pos >> 2,
      labels = deserializeVecErrorLabel((pos + 16) | 0),
      code = deserializeOptionBoxErrorCode((pos + 72) | 0),
      node = {
        severity: ENUM_PAYLOADS[STATE.uint8[(pos + 80) | 0] + 108],
        message: null,
        labels,
        helpMessage: null,
        codeframe: null,
        code,
      },
      strOffset = (int32[pos32] - sourceStartPos) | 0;
    node.message =
      strOffset >= 0
        ? sourceTextLatin.substr(strOffset, int32[pos32 + 2])
        : deserializeStrSlow(pos);
    node.helpMessage = deserializeOptionStr((pos + 40) | 0);
    var strOffset = (int32[pos32 + 14] - sourceStartPos) | 0;
    node.codeframe =
      strOffset >= 0
        ? sourceTextLatin.substr(strOffset, int32[pos32 + 16])
        : deserializeStrSlow((pos + 56) | 0);
    return node;
  },
  deserializeErrorCode = (pos) => {
    var node = {
      scope: null,
      name: null,
    };
    node.scope = deserializeOptionStr(pos);
    node.name = deserializeOptionStr((pos + 16) | 0);
    return node;
  },
  deserializeErrorLabel = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      node = {
        message: null,
        start: (start = int32[pos32]),
        end: (end = int32[pos32 + 1]),
        range: [start, end],
      };
    node.message = deserializeOptionStr((pos + 8) | 0);
    return node;
  },
  deserializeEcmaScriptModule = (pos) => {
    var staticImports = deserializeVecStaticImport(pos),
      staticExports = deserializeVecStaticExport((pos + 24) | 0),
      dynamicImports = deserializeVecDynamicImport((pos + 48) | 0),
      importMetas = deserializeVecSpan((pos + 72) | 0);
    return {
      hasModuleSyntax: STATE.uint8[(pos + 96) | 0] !== 0,
      staticImports,
      staticExports,
      dynamicImports,
      importMetas,
    };
  },
  deserializeStaticImport = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      moduleRequest = deserializeNameSpan((pos + 8) | 0),
      entries = deserializeVecImportEntry((pos + 32) | 0);
    return {
      moduleRequest,
      entries,
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
    };
  },
  deserializeStaticExport = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start,
      end,
      entries = deserializeVecExportEntry((pos + 8) | 0);
    return {
      entries,
      start: (start = int32[pos32]),
      end: (end = int32[pos32 + 1]),
      range: [start, end],
    };
  },
  deserializeStrSlow = (pos) => {
    var { int32, uint8 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    pos = int32[pos32];
    // `STRING_DECODE_CROSSOVER` is the length above which `utf8Slice` is faster than the loop below
    // plus `fromCharCode`. `utf8Slice` has a high fixed cost (it calls into C++), but is cheap
    // per byte. The loop is the opposite.
    //
    // The value was chosen with a microbenchmark which replays every string which takes this
    // slow path when parsing the T3 Code repo (8,662 files), on Apple Silicon with Node.js 26:
    // - For all-ASCII strings, the loop and `utf8Slice` cost the same at about 31 bytes.
    // - About 5% of strings which the loop scans contain non-ASCII bytes. They fall through
    //   to `utf8Slice`, so pay for both. That moves the optimum down to about 30.
    // - All values from 24 to 48 performed the same, within noise. 16 and 64 were slower.
    //
    // Strings which start before `nonAsciiStrsEndPos` are copies of strings from source text
    // which contain non-ASCII characters. Don't check their bytes, as they'd fail the check.
    // Use `utf8Slice` for them instead (below).
    if (len <= 30 && pos >= STATE.nonAsciiStrsEndPos) {
      // Use `fromCharCode.apply` with a temp array of correct length.
      // Copy bytes into temp array, and combine them with `|` to check for non-ASCII bytes
      // once at the end. If any byte is non-ASCII, use `utf8Slice`.
      //
      // This loop is byte-by-byte, because strings outside source text contain arbitrary AST data
      // or uninitialized bytes before/after them, so checking several bytes at a time would often
      // produce false positives.
      //
      // Empty strings in the AST are in source text, so they take the fast path, and don't get here.
      // An empty string created after parsing (e.g. in an error) can. For it, the loop doesn't run,
      // and `fromCharCode.apply` is called with an empty array, which returns an empty string.
      // So this can't read bytes outside of the committed region of the buffer.
      //
      // `len = arr.length` is a no-op - always `STRING_DECODE_ARRAYS[len].length === len`.
      // But bounding the loop with `arr.length` gives that to V8 as a static fact,
      // and allows it to remove the bounds checks on assignments to `arr[i]` in the loop.
      var arr = STRING_DECODE_ARRAYS[len],
        bits = 0,
        i = 0;
      len = arr.length;
      for (; i < len; i++) bits |= arr[i] = uint8[(pos + i) | 0];
      // If all ASCII, call `fromCharCode` with temp array
      if (bits < 128) return fromCharCode.apply(null, arr);
    }
    // Fall back to `utf8Slice` for strings longer than 30 bytes, or containing non-ASCII bytes
    // (including copies of strings from source text)
    return utf8Slice.call(uint8, pos, (pos + len) | 0);
  },
  deserializeVecComment = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeComment(pos);
      pos = (pos + 24) | 0;
    }
    return arr;
  },
  deserializeOptionHashbang = (pos, parent) =>
    STATE.int32[(pos >> 2) + 4] === 0 ? null : deserializeHashbang(pos, parent),
  deserializeVecDirective = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeDirective(pos, parent);
      pos = (pos + 80) | 0;
    }
    return arr;
  },
  deserializeVecStatement = (pos, parent, arr) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return arr === void 0 ? [] : arr;
    pos = int32[pos32];
    var i = 0;
    if (arr === void 0 || arr.length === 0) arr = Array(len);
    else {
      i = arr.length;
      arr.length = (i + len) | 0;
    }
    var end = (i + len) | 0;
    for (; i < end; i = (i + 1) | 0) {
      arr[i] = deserializeStatement(pos, parent);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeVecArrayExpressionElement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeArrayExpressionElement(pos, parent);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeVecObjectPropertyKind = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeObjectPropertyKind(pos, parent);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeVecTemplateElement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeTemplateElement(pos, parent);
      pos = (pos + 48) | 0;
    }
    return arr;
  },
  deserializeVecExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeExpression(pos, parent);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeOptionBoxTSTypeParameterInstantiation = (pos, parent) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeTSTypeParameterInstantiation(pos, parent);
  },
  deserializeJSStrSlow = (pos) => {
    var { uint8 } = STATE;
    if (uint8[(pos + 12) | 0] === 0) return deserializeStrSlow(pos);
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    pos = int32[pos32];
    var end = (pos + len) | 0,
      out = "";
    for (; pos < end;) {
      var first = uint8[pos++],
        codePoint =
          first < 128
            ? first
            : first < 224
              ? ((first & 31) << 6) | (uint8[pos++] & 63)
              : first < 240
                ? ((first & 15) << 12) | ((uint8[pos++] & 63) << 6) | (uint8[pos++] & 63)
                : ((first & 7) << 18)
                  | ((uint8[pos++] & 63) << 12)
                  | ((uint8[pos++] & 63) << 6)
                  | (uint8[pos++] & 63);
      // Unlike UTF-8 decoders, `fromCodePoint` preserves surrogate code points
      out += String.fromCodePoint(codePoint);
    }
    return out;
  },
  deserializeOptionJSStr = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      offset = int32[pos32];
    if (offset === 0) return null;
    // String which starts at or after start of source text is within source text,
    // and all ASCII. So slice it from `sourceTextLatin`.
    offset = (offset - STATE.sourceStartPos) | 0;
    return offset >= 0
      ? STATE.sourceTextLatin.substr(offset, int32[pos32 + 2])
      : deserializeJSStrSlow(pos);
  },
  deserializeVecArgument = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeArgument(pos, parent);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeVecArrayAssignmentTargetElement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeArrayAssignmentTargetElement(pos, parent);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeOptionBoxAssignmentTargetRest = (pos, parent) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeAssignmentTargetRest(pos, parent);
  },
  deserializeVecAssignmentTargetProperty = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeAssignmentTargetProperty(pos, parent);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeOptionExpression = (pos, parent) =>
    STATE.uint8[pos] === 255 ? null : deserializeExpression(pos, parent),
  deserializeVecVariableDeclarator = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeVariableDeclarator(pos, parent);
      pos = (pos + 56) | 0;
    }
    return arr;
  },
  deserializeOptionBoxTSTypeAnnotation = (pos, parent) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeTSTypeAnnotation(pos, parent);
  },
  deserializeOptionStatement = (pos, parent) =>
    STATE.uint8[pos] === 255 ? null : deserializeStatement(pos, parent),
  deserializeOptionForStatementInit = (pos, parent) =>
    STATE.uint8[pos] === 255 ? null : deserializeForStatementInit(pos, parent),
  deserializeOptionLabelIdentifier = (pos, parent) =>
    STATE.int32[(pos >> 2) + 4] === 0 ? null : deserializeLabelIdentifier(pos, parent),
  deserializeVecSwitchCase = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeSwitchCase(pos, parent);
      pos = (pos + 56) | 0;
    }
    return arr;
  },
  deserializeOptionBoxCatchClause = (pos, parent) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeCatchClause(pos, parent);
  },
  deserializeOptionBoxBlockStatement = (pos, parent) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeBlockStatement(pos, parent);
  },
  deserializeOptionCatchParameter = (pos, parent) =>
    STATE.uint8[(pos + 16) | 0] === 255 ? null : deserializeCatchParameter(pos, parent),
  deserializeVecBindingProperty = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeBindingProperty(pos, parent);
      pos = (pos + 48) | 0;
    }
    return arr;
  },
  deserializeOptionBoxBindingRestElement = (pos, parent) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeBindingRestElement(pos, parent);
  },
  deserializeVecArrayPatternElement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeArrayPatternElement(pos, parent);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeOptionBindingIdentifier = (pos, parent) =>
    STATE.int32[(pos >> 2) + 4] === 0 ? null : deserializeBindingIdentifier(pos, parent),
  deserializeOptionBoxTSTypeParameterDeclaration = (pos, parent) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeTSTypeParameterDeclaration(pos, parent);
  },
  deserializeOptionBoxFunctionBody = (pos, parent) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeFunctionBody(pos, parent);
  },
  deserializeVecFormalParameter = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeFormalParameter(pos, parent);
      pos = (pos + 72) | 0;
    }
    return arr;
  },
  deserializeVecDecorator = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeDecorator(pos, parent);
      pos = (pos + 32) | 0;
    }
    return arr;
  },
  deserializeOptionBoxExpression = (pos, parent) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeExpression(pos, parent);
  },
  deserializeVecTSClassImplements = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeTSClassImplements(pos, parent);
      pos = (pos + 40) | 0;
    }
    return arr;
  },
  deserializeVecClassElement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeClassElement(pos, parent);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeVecImportDeclarationSpecifier = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeImportDeclarationSpecifier(pos, parent);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeVecImportAttribute = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeImportAttribute(pos, parent);
      pos = (pos + 120) | 0;
    }
    return arr;
  },
  deserializeVecExportSpecifier = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeExportSpecifier(pos, parent);
      pos = (pos + 128) | 0;
    }
    return arr;
  },
  deserializeOptionModuleExportName = (pos, parent) =>
    STATE.uint8[pos] === 255 ? null : deserializeModuleExportName(pos, parent),
  deserializeOptionStr = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      offset = int32[pos32];
    if (offset === 0) return null;
    // String which starts at or after start of source text is within source text,
    // and all ASCII. So slice it from `sourceTextLatin`.
    offset = (offset - STATE.sourceStartPos) | 0;
    return offset >= 0
      ? STATE.sourceTextLatin.substr(offset, int32[pos32 + 2])
      : deserializeStrSlow(pos);
  },
  deserializeVecJSXChild = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeJSXChild(pos, parent);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeOptionBoxJSXClosingElement = (pos, parent) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeJSXClosingElement(pos, parent);
  },
  deserializeVecJSXAttributeItem = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeJSXAttributeItem(pos, parent);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeOptionJSXAttributeValue = (pos, parent) =>
    STATE.uint8[pos] === 255 ? null : deserializeJSXAttributeValue(pos, parent),
  deserializeVecTSEnumMember = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeTSEnumMember(pos, parent);
      pos = (pos + 48) | 0;
    }
    return arr;
  },
  deserializeVecTSType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeTSType(pos, parent);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeVecTSTupleElement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeTSTupleElement(pos, parent);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeOptionTSType = (pos, parent) =>
    STATE.uint8[pos] === 255 ? null : deserializeTSType(pos, parent),
  deserializeVecTSTypeParameter = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeTSTypeParameter(pos, parent);
      pos = (pos + 80) | 0;
    }
    return arr;
  },
  deserializeVecTSInterfaceHeritage = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeTSInterfaceHeritage(pos, parent);
      pos = (pos + 40) | 0;
    }
    return arr;
  },
  deserializeVecTSSignature = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeTSSignature(pos, parent);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeOptionBoxTSModuleBlock = (pos, parent) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeTSModuleBlock(pos, parent);
  },
  deserializeOptionBoxObjectExpression = (pos, parent) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeObjectExpression(pos, parent);
  },
  deserializeOptionTSImportTypeQualifier = (pos, parent) =>
    STATE.uint8[pos] === 2 ? null : deserializeTSImportTypeQualifier(pos, parent),
  deserializeOptionNameSpan = (pos) =>
    STATE.int32[(pos >> 2) + 2] === 0 ? null : deserializeNameSpan(pos),
  deserializeVecError = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeError(pos);
      pos = (pos + 88) | 0;
    }
    return arr;
  },
  deserializeVecErrorLabel = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeErrorLabel(pos);
      pos = (pos + 24) | 0;
    }
    return arr;
  },
  deserializeOptionBoxErrorCode = (pos) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeErrorCode(pos);
  },
  deserializeVecStaticImport = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeStaticImport(pos);
      pos = (pos + 56) | 0;
    }
    return arr;
  },
  deserializeVecStaticExport = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeStaticExport(pos);
      pos = (pos + 32) | 0;
    }
    return arr;
  },
  deserializeVecDynamicImport = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeDynamicImport(pos);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeVecSpan = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeSpan(pos);
      pos = (pos + 8) | 0;
    }
    return arr;
  },
  deserializeVecImportEntry = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeImportEntry(pos);
      pos = (pos + 96) | 0;
    }
    return arr;
  },
  deserializeVecExportEntry = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeExportEntry(pos);
      pos = (pos + 144) | 0;
    }
    return arr;
  };
