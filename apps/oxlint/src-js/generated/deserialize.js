// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/raw_transfer/mod.rs`.

import { tokens, initTokens } from "../plugins/tokens.js";
import { comments, initComments } from "../plugins/comments.js";
import { computeLoc } from "../plugins/location.js";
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
  { utf8Slice, latin1Slice } = Buffer.prototype,
  AstNode = class {
    #loc = null;
    constructor(type) {
      this.type = type;
    }
    static {
      delete this.prototype.constructor;
      Object.defineProperty(this.prototype, "loc", {
        // Note: Not configurable
        get() {
          var loc = this.#loc;
          loc === null && (this.#loc = loc = computeLoc(this.start, this.end));
          return loc;
        },
        enumerable: true,
      });
    }
  };
// V8 initially gives `AstNode` objects space for 10 properties in-object (including `#loc`).
// When the 7th `AstNode` is created, V8 shrinks that to the most properties any `AstNode`
// has had so far, for all `AstNode`s created afterwards (V8's in-object slack tracking).
//
// If the first nodes deserialized on a thread were all small, all nodes for the rest of
// the thread's life would get less in-object space, and larger nodes would need an extra
// allocation for the properties which don't fit. In unlikely event that GC had freed
// all the earlier nodes by then, V8 would shrink `AstNode`s to no in-object space at all.
//
// Prevent this by creating 7 nodes with 10 properties here, so V8 fixes the size at 10
// before any real nodes are created. Property names don't matter, only the count.
// Keep the nodes alive in an array until all 7 are created, so GC can't free them
// before V8 fixes the size.
{
  let nodes = [];
  for (let i = 0; i < 7; i++) {
    let node = new AstNode("Dummy");
    node.a = node.b = node.c = node.d = node.e = node.f = node.g = node.h = null;
    nodes.push(node);
  }
}

export const deserializeProgramOnly = (buffer, sourceText, sourceStartPos, sourceByteLen) =>
    deserializeWith(buffer, sourceText, sourceStartPos, sourceByteLen, deserializeProgram),
  // Get `sourceType` of `Program`, without deserializing the AST.
  // Reads from `buffer`, not `STATE`. `STATE` only holds the buffer while deserializing the AST.
  deserializeSourceTypeOnly = (buffer) =>
    ENUM_PAYLOADS[buffer.uint8[(buffer.int32[536870891] + 145) | 0] + 54],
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
      node$0,
      start = int32[pos32],
      end = int32[pos32 + 1],
      program = (
        (node$0 = new AstNode("Program")),
        (node$0.body = null),
        (node$0.sourceType = ENUM_PAYLOADS[STATE.uint8[(pos + 145) | 0] + 54]),
        Object.defineProperty(node$0, "comments", {
          get() {
            comments === null && initComments();
            return comments;
          },
          enumerable: true,
          configurable: true,
        }),
        Object.defineProperty(node$0, "tokens", {
          get() {
            tokens === null && initTokens();
            return tokens;
          },
          enumerable: true,
          configurable: true,
        }),
        (node$0.start = start),
        (node$0.end = end),
        (node$0.range = [start, end]),
        (node$0.parent = null),
        node$0
      ),
      body = deserializeVecDirective((pos + 88) | 0, program);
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
      node$0 = new AstNode("Identifier"),
      start,
      end,
      node = (
        (node$0.decorators = []),
        (node$0.name = null),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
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
      node$0 = new AstNode("Identifier"),
      start,
      end,
      node = (
        (node$0.decorators = []),
        (node$0.name = null),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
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
      node$0 = new AstNode("Identifier"),
      start,
      end,
      node = (
        (node$0.decorators = []),
        (node$0.name = null),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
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
      node$0 = new AstNode("Identifier"),
      start,
      end,
      node = (
        (node$0.decorators = []),
        (node$0.name = null),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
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
      node$0 = new AstNode("ThisExpression"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeArrayExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ArrayExpression"),
      start,
      end,
      node = (
        (node$0.elements = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("ObjectExpression"),
      start,
      end,
      node = (
        (node$0.properties = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("Property"),
      start,
      end,
      node = (
        (node$0.kind = "init"),
        (node$0.key = null),
        (node$0.value = null),
        (node$0.method = false),
        (node$0.shorthand = uint8[(pos + 12) | 0] !== 0),
        (node$0.computed = uint8[(pos + 16) | 0] < 64),
        (node$0.optional = false),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.key = deserializePropertyKey((pos + 16) | 0, node);
    node.value = deserializeExpression((pos + 32) | 0, node);
    return node;
  },
  deserializeObjectMethodProperty = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("Property"),
      start,
      end,
      node = (
        (node$0.kind = ENUM_PAYLOADS[uint8[(pos + 12) | 0]]),
        (node$0.key = null),
        (node$0.value = null),
        (node$0.method = uint8[(pos + 12) | 0] === 0),
        (node$0.shorthand = false),
        (node$0.computed = uint8[(pos + 16) | 0] < 64),
        (node$0.optional = false),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("TemplateLiteral"),
      start,
      end,
      node = (
        (node$0.quasis = null),
        (node$0.expressions = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.quasis = deserializeVecTemplateElement((pos + 16) | 0, node);
    node.expressions = deserializeVecExpression((pos + 40) | 0, node);
    return node;
  },
  deserializeTaggedTemplateExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TaggedTemplateExpression"),
      start,
      end,
      node = (
        (node$0.tag = null),
        (node$0.typeArguments = null),
        (node$0.quasi = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.tag = deserializeExpression((pos + 16) | 0, node);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0, node);
    node.quasi = deserializeTemplateLiteral((pos + 40) | 0, node);
    return node;
  },
  deserializeTemplateElement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0,
      start,
      end,
      value = deserializeTemplateElementValue((pos + 16) | 0),
      tail = STATE.uint8[(pos + 12) | 0];
    return (
      (node$0 = new AstNode("TemplateElement")),
      (node$0.value = value),
      (node$0.tail = tail !== 0),
      (node$0.start = start = (int32[pos32] - 1) | 0),
      (node$0.end = end = (int32[pos32 + 1] + 2 - tail) | 0),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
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
      node$0 = new AstNode("MemberExpression"),
      start,
      end,
      node = (
        (node$0.object = null),
        (node$0.property = null),
        (node$0.optional = STATE.uint8[(pos + 12) | 0] !== 0),
        (node$0.computed = true),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.object = deserializeExpression((pos + 16) | 0, node);
    node.property = deserializeExpression((pos + 32) | 0, node);
    return node;
  },
  deserializeStaticMemberExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("MemberExpression"),
      start,
      end,
      node = (
        (node$0.object = null),
        (node$0.property = null),
        (node$0.optional = STATE.uint8[(pos + 12) | 0] !== 0),
        (node$0.computed = false),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.object = deserializeExpression((pos + 16) | 0, node);
    node.property = deserializeIdentifierName((pos + 32) | 0, node);
    return node;
  },
  deserializePrivateFieldExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("MemberExpression"),
      start,
      end,
      node = (
        (node$0.object = null),
        (node$0.property = null),
        (node$0.optional = STATE.uint8[(pos + 12) | 0] !== 0),
        (node$0.computed = false),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.object = deserializeExpression((pos + 16) | 0, node);
    node.property = deserializePrivateIdentifier((pos + 32) | 0, node);
    return node;
  },
  deserializeCallExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("CallExpression"),
      start,
      end,
      node = (
        (node$0.callee = null),
        (node$0.typeArguments = null),
        (node$0.arguments = null),
        (node$0.optional = STATE.uint8[(pos + 12) | 0] !== 0),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.callee = deserializeExpression((pos + 16) | 0, node);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0, node);
    node.arguments = deserializeVecArgument((pos + 40) | 0, node);
    return node;
  },
  deserializeNewExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("NewExpression"),
      start,
      end,
      node = (
        (node$0.callee = null),
        (node$0.typeArguments = null),
        (node$0.arguments = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.callee = deserializeExpression((pos + 16) | 0, node);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0, node);
    node.arguments = deserializeVecArgument((pos + 40) | 0, node);
    return node;
  },
  deserializeImportMeta = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0,
      start = int32[pos32],
      end = int32[pos32 + 1],
      node = (
        (node$0 = new AstNode("MetaProperty")),
        (node$0.meta = null),
        (node$0.property = null),
        (node$0.start = start),
        (node$0.end = end),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
      importEnd = end === 0 ? 0 : (start + 6) | 0;
    node.meta = (
      (node$0 = new AstNode("Identifier")),
      (node$0.decorators = []),
      (node$0.name = "import"),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start),
      (node$0.end = importEnd),
      (node$0.range = [start, importEnd]),
      (node$0.parent = node),
      node$0
    );
    var metaStart = end === 0 ? 0 : (end - 4) | 0;
    node.property = (
      (node$0 = new AstNode("Identifier")),
      (node$0.decorators = []),
      (node$0.name = "meta"),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = metaStart),
      (node$0.end = end),
      (node$0.range = [metaStart, end]),
      (node$0.parent = node),
      node$0
    );
    return node;
  },
  deserializeNewTarget = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0,
      start = int32[pos32],
      end = int32[pos32 + 1],
      node = (
        (node$0 = new AstNode("MetaProperty")),
        (node$0.meta = null),
        (node$0.property = null),
        (node$0.start = start),
        (node$0.end = end),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
      newEnd = end === 0 ? 0 : (start + 3) | 0;
    node.meta = (
      (node$0 = new AstNode("Identifier")),
      (node$0.decorators = []),
      (node$0.name = "new"),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start),
      (node$0.end = newEnd),
      (node$0.range = [start, newEnd]),
      (node$0.parent = node),
      node$0
    );
    var targetStart = end === 0 ? 0 : (end - 6) | 0;
    node.property = (
      (node$0 = new AstNode("Identifier")),
      (node$0.decorators = []),
      (node$0.name = "target"),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = targetStart),
      (node$0.end = end),
      (node$0.range = [targetStart, end]),
      (node$0.parent = node),
      node$0
    );
    return node;
  },
  deserializeSpreadElement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("SpreadElement"),
      start,
      end,
      node = (
        (node$0.argument = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("UpdateExpression"),
      start,
      end,
      node = (
        (node$0.operator = ENUM_PAYLOADS[uint8[(pos + 12) | 0] + 106]),
        (node$0.prefix = uint8[(pos + 13) | 0] !== 0),
        (node$0.argument = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.argument = deserializeSimpleAssignmentTarget((pos + 16) | 0, node);
    return node;
  },
  deserializeUnaryExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("UnaryExpression"),
      start,
      end,
      node = (
        (node$0.operator = ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 99]),
        (node$0.argument = null),
        (node$0.prefix = true),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.argument = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeBinaryExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("BinaryExpression"),
      start,
      end,
      node = (
        (node$0.left = null),
        (node$0.operator = ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 74]),
        (node$0.right = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.left = deserializeExpression((pos + 16) | 0, node);
    node.right = deserializeExpression((pos + 32) | 0, node);
    return node;
  },
  deserializePrivateInExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("BinaryExpression"),
      start,
      end,
      node = (
        (node$0.left = null),
        (node$0.operator = "in"),
        (node$0.right = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.left = deserializePrivateIdentifier((pos + 16) | 0, node);
    node.right = deserializeExpression((pos + 48) | 0, node);
    return node;
  },
  deserializeLogicalExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("LogicalExpression"),
      start,
      end,
      node = (
        (node$0.left = null),
        (node$0.operator = ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 96]),
        (node$0.right = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.left = deserializeExpression((pos + 16) | 0, node);
    node.right = deserializeExpression((pos + 32) | 0, node);
    return node;
  },
  deserializeConditionalExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ConditionalExpression"),
      start,
      end,
      node = (
        (node$0.test = null),
        (node$0.consequent = null),
        (node$0.alternate = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.test = deserializeExpression((pos + 16) | 0, node);
    node.consequent = deserializeExpression((pos + 32) | 0, node);
    node.alternate = deserializeExpression((pos + 48) | 0, node);
    return node;
  },
  deserializeAssignmentExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("AssignmentExpression"),
      start,
      end,
      node = (
        (node$0.operator = ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 58]),
        (node$0.left = null),
        (node$0.right = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("ArrayPattern"),
      start,
      end,
      node = (
        (node$0.decorators = []),
        (node$0.elements = null),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
      elements = deserializeVecArrayAssignmentTargetElement((pos + 16) | 0, node),
      rest = deserializeOptionBoxAssignmentTargetRest((pos + 40) | 0, node);
    rest !== null && elements.push(rest);
    node.elements = elements;
    return node;
  },
  deserializeObjectAssignmentTarget = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ObjectPattern"),
      start,
      end,
      node = (
        (node$0.decorators = []),
        (node$0.properties = null),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
      properties = deserializeVecAssignmentTargetProperty((pos + 16) | 0, node),
      rest = deserializeOptionBoxAssignmentTargetRest((pos + 40) | 0, node);
    rest !== null && properties.push(rest);
    node.properties = properties;
    return node;
  },
  deserializeAssignmentTargetRest = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("RestElement"),
      start,
      end,
      node = (
        (node$0.decorators = []),
        (node$0.argument = null),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.value = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("AssignmentPattern"),
      start,
      end,
      node = (
        (node$0.decorators = []),
        (node$0.left = null),
        (node$0.right = null),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0,
      start = int32[pos32],
      end = int32[pos32 + 1],
      node = (
        (node$0 = new AstNode("Property")),
        (node$0.kind = "init"),
        (node$0.key = null),
        (node$0.value = null),
        (node$0.method = false),
        (node$0.shorthand = true),
        (node$0.computed = false),
        (node$0.optional = false),
        (node$0.start = start),
        (node$0.end = end),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
      key = deserializeIdentifierReference((pos + 16) | 0, node);
    node.key = key; // Clone `key`
    var keyStart,
      keyEnd,
      value = (
        (node$0 = new AstNode("Identifier")),
        (node$0.decorators = []),
        (node$0.name = key.name),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.start = keyStart = key.start),
        (node$0.end = keyEnd = key.end),
        (node$0.range = [keyStart, keyEnd]),
        (node$0.parent = node),
        node$0
      ),
      init = deserializeOptionExpression((pos + 48) | 0, node);
    if (init !== null) {
      var left = value;
      value = (
        (node$0 = new AstNode("AssignmentPattern")),
        (node$0.decorators = []),
        (node$0.left = left),
        (node$0.right = init),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.start = start),
        (node$0.end = end),
        (node$0.range = [start, end]),
        (node$0.parent = node),
        node$0
      );
      left.parent = value;
      init.parent = value;
    }
    node.value = value;
    return node;
  },
  deserializeAssignmentTargetPropertyProperty = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("Property"),
      start,
      end,
      node = (
        (node$0.kind = "init"),
        (node$0.key = null),
        (node$0.value = null),
        (node$0.method = false),
        (node$0.shorthand = false),
        (node$0.computed = STATE.uint8[(pos + 16) | 0] < 64),
        (node$0.optional = false),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.key = deserializePropertyKey((pos + 16) | 0, node);
    node.value = deserializeAssignmentTargetMaybeDefault((pos + 32) | 0, node);
    return node;
  },
  deserializeSequenceExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("SequenceExpression"),
      start,
      end,
      node = (
        (node$0.expressions = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.expressions = deserializeVecExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeSuper = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("Super"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeAwaitExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("AwaitExpression"),
      start,
      end,
      node = (
        (node$0.argument = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.argument = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeChainExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ChainExpression"),
      start,
      end,
      node = (
        (node$0.expression = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
  deserializeParenthesizedExpression = (pos, parent) =>
    deserializeExpression((pos + 16) | 0, parent),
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
      node$0 = new AstNode("ExpressionStatement"),
      start,
      end,
      node = (
        (node$0.expression = null),
        (node$0.directive = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.expression = deserializeStringLiteral((pos + 16) | 0, node);
    var strOffset = (int32[pos32 + 16] - STATE.sourceStartPos) | 0;
    node.directive =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 18])
        : deserializeStrSlow((pos + 64) | 0);
    return node;
  },
  deserializeBlockStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("BlockStatement"),
      start,
      end,
      node = (
        (node$0.body = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("VariableDeclaration"),
      start,
      end,
      node = (
        (node$0.kind = ENUM_PAYLOADS[uint8[(pos + 12) | 0] + 3]),
        (node$0.declarations = null),
        (node$0.declare = uint8[(pos + 13) | 0] !== 0),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.declarations = deserializeVecVariableDeclarator((pos + 16) | 0, node);
    return node;
  },
  deserializeVariableDeclarator = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("VariableDeclarator"),
      start,
      end,
      node = (
        (node$0.id = null),
        (node$0.init = null),
        (node$0.definite = STATE.uint8[(pos + 12) | 0] !== 0),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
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
      node$0 = new AstNode("EmptyStatement"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeExpressionStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ExpressionStatement"),
      start,
      end,
      node = (
        (node$0.expression = null),
        (node$0.directive = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.expression = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeIfStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("IfStatement"),
      start,
      end,
      node = (
        (node$0.test = null),
        (node$0.consequent = null),
        (node$0.alternate = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.test = deserializeExpression((pos + 16) | 0, node);
    node.consequent = deserializeStatement((pos + 32) | 0, node);
    node.alternate = deserializeOptionStatement((pos + 48) | 0, node);
    return node;
  },
  deserializeDoWhileStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("DoWhileStatement"),
      start,
      end,
      node = (
        (node$0.body = null),
        (node$0.test = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.body = deserializeStatement((pos + 16) | 0, node);
    node.test = deserializeExpression((pos + 32) | 0, node);
    return node;
  },
  deserializeWhileStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("WhileStatement"),
      start,
      end,
      node = (
        (node$0.test = null),
        (node$0.body = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.test = deserializeExpression((pos + 16) | 0, node);
    node.body = deserializeStatement((pos + 32) | 0, node);
    return node;
  },
  deserializeForStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ForStatement"),
      start,
      end,
      node = (
        (node$0.init = null),
        (node$0.test = null),
        (node$0.update = null),
        (node$0.body = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("ForInStatement"),
      start,
      end,
      node = (
        (node$0.left = null),
        (node$0.right = null),
        (node$0.body = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("ForOfStatement"),
      start,
      end,
      node = (
        (node$0.await = STATE.uint8[(pos + 64) | 0] !== 0),
        (node$0.left = null),
        (node$0.right = null),
        (node$0.body = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.left = deserializeForStatementLeft((pos + 16) | 0, node);
    node.right = deserializeExpression((pos + 32) | 0, node);
    node.body = deserializeStatement((pos + 48) | 0, node);
    return node;
  },
  deserializeContinueStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ContinueStatement"),
      start,
      end,
      node = (
        (node$0.label = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.label = deserializeOptionLabelIdentifier((pos + 16) | 0, node);
    return node;
  },
  deserializeBreakStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("BreakStatement"),
      start,
      end,
      node = (
        (node$0.label = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.label = deserializeOptionLabelIdentifier((pos + 16) | 0, node);
    return node;
  },
  deserializeReturnStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ReturnStatement"),
      start,
      end,
      node = (
        (node$0.argument = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.argument = deserializeOptionExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeWithStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("WithStatement"),
      start,
      end,
      node = (
        (node$0.object = null),
        (node$0.body = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.object = deserializeExpression((pos + 16) | 0, node);
    node.body = deserializeStatement((pos + 32) | 0, node);
    return node;
  },
  deserializeSwitchStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("SwitchStatement"),
      start,
      end,
      node = (
        (node$0.discriminant = null),
        (node$0.cases = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.discriminant = deserializeExpression((pos + 16) | 0, node);
    node.cases = deserializeVecSwitchCase((pos + 32) | 0, node);
    return node;
  },
  deserializeSwitchCase = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("SwitchCase"),
      start,
      end,
      node = (
        (node$0.test = null),
        (node$0.consequent = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.test = deserializeOptionExpression((pos + 16) | 0, node);
    node.consequent = deserializeVecStatement((pos + 32) | 0, node);
    return node;
  },
  deserializeLabeledStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("LabeledStatement"),
      start,
      end,
      node = (
        (node$0.label = null),
        (node$0.body = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.label = deserializeLabelIdentifier((pos + 16) | 0, node);
    node.body = deserializeStatement((pos + 48) | 0, node);
    return node;
  },
  deserializeThrowStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ThrowStatement"),
      start,
      end,
      node = (
        (node$0.argument = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.argument = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeTryStatement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TryStatement"),
      start,
      end,
      node = (
        (node$0.block = null),
        (node$0.handler = null),
        (node$0.finalizer = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.block = deserializeBlockStatement(int32[pos32 + 4], node);
    node.handler = deserializeOptionBoxCatchClause((pos + 24) | 0, node);
    node.finalizer = deserializeOptionBoxBlockStatement((pos + 32) | 0, node);
    return node;
  },
  deserializeCatchClause = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("CatchClause"),
      start,
      end,
      node = (
        (node$0.param = null),
        (node$0.body = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("DebuggerStatement"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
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
      node$0 = new AstNode("AssignmentPattern"),
      start,
      end,
      node = (
        (node$0.decorators = []),
        (node$0.left = null),
        (node$0.right = null),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.left = deserializeBindingPattern((pos + 16) | 0, node);
    node.right = deserializeExpression((pos + 32) | 0, node);
    return node;
  },
  deserializeObjectPattern = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ObjectPattern"),
      start,
      end,
      node = (
        (node$0.decorators = []),
        (node$0.properties = null),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
      properties = deserializeVecBindingProperty((pos + 16) | 0, node),
      rest = deserializeOptionBoxBindingRestElement((pos + 40) | 0, node);
    rest !== null && properties.push(rest);
    node.properties = properties;
    return node;
  },
  deserializeBindingProperty = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("Property"),
      start,
      end,
      node = (
        (node$0.kind = "init"),
        (node$0.key = null),
        (node$0.value = null),
        (node$0.method = false),
        (node$0.shorthand = uint8[(pos + 12) | 0] !== 0),
        (node$0.computed = uint8[(pos + 16) | 0] < 64),
        (node$0.optional = false),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.key = deserializePropertyKey((pos + 16) | 0, node);
    node.value = deserializeBindingPattern((pos + 32) | 0, node);
    return node;
  },
  deserializeArrayPattern = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ArrayPattern"),
      start,
      end,
      node = (
        (node$0.decorators = []),
        (node$0.elements = null),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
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
      node$0 = new AstNode("RestElement"),
      start,
      end,
      node = (
        (node$0.decorators = []),
        (node$0.argument = null),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.value = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.argument = deserializeBindingPattern((pos + 16) | 0, node);
    return node;
  },
  deserializeFunction = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode(ENUM_PAYLOADS[uint8[(pos + 88) | 0] + 8]),
      start,
      end,
      node = (
        (node$0.id = null),
        (node$0.generator = uint8[(pos + 89) | 0] !== 0),
        (node$0.async = uint8[(pos + 90) | 0] !== 0),
        (node$0.declare = uint8[(pos + 91) | 0] !== 0),
        (node$0.typeParameters = null),
        (node$0.params = null),
        (node$0.returnType = null),
        (node$0.body = null),
        (node$0.expression = false),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0,
      params = deserializeVecFormalParameter((pos + 16) | 0, parent);
    pos = int32[(pos >> 2) + 10];
    if (pos !== 0) {
      var start,
        end,
        decorators,
        rest = (
          (node$0 = new AstNode("RestElement")),
          (node$0.decorators = []),
          (node$0.argument = null),
          (node$0.optional = false),
          (node$0.typeAnnotation = null),
          (node$0.value = null),
          (node$0.start = start = int32[(pos >> 2) + 10]),
          (node$0.end = end = int32[(pos >> 2) + 11]),
          (node$0.range = [start, end]),
          (node$0.parent = parent),
          node$0
        );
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
    var { int32, uint8 } = STATE,
      pos32 = pos >> 2,
      node$0,
      // Variables used only in TS or only in JS AST are declared here, not in the blocks
      // which use them, so the minifier can remove them when it removes those blocks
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
        param = (
          (node$0 = new AstNode("AssignmentPattern")),
          (node$0.decorators = null),
          (node$0.left = null),
          (node$0.right = null),
          (node$0.optional = optional),
          (node$0.typeAnnotation = null),
          (node$0.start = start = int32[pos32]),
          (node$0.end = end = int32[pos32 + 1]),
          (node$0.range = [start, end]),
          (node$0.parent = parent),
          node$0
        );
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
      param = (
        (node$0 = new AstNode("TSParameterProperty")),
        (node$0.accessibility = accessibility),
        (node$0.decorators = null),
        (node$0.override = override),
        (node$0.parameter = null),
        (node$0.readonly = readonly),
        (node$0.static = false),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
      param.decorators = deserializeVecDecorator((pos + 16) | 0, param);
      if (hasInitializer) {
        pattern = deserializeBindingPattern((pos + 40) | 0, param);
        initializer = deserializeOptionBoxExpression((pos + 64) | 0, param);
        assignParam = (
          (node$0 = new AstNode("AssignmentPattern")),
          (node$0.decorators = []),
          (node$0.left = null),
          (node$0.right = null),
          (node$0.optional = false),
          (node$0.typeAnnotation = null),
          (node$0.start = assignStart = pattern.start),
          (node$0.end = assignEnd = initializer.end),
          (node$0.range = [assignStart, assignEnd]),
          (node$0.parent = param),
          node$0
        );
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
      node$0 = new AstNode("BlockStatement"),
      start,
      end,
      node = (
        (node$0.body = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("ArrowFunctionExpression"),
      start,
      end,
      node = (
        (node$0.expression = uint8[(pos + 40) | 0] !== 64),
        (node$0.async = uint8[(pos + 56) | 0] !== 0),
        (node$0.typeParameters = null),
        (node$0.params = null),
        (node$0.returnType = null),
        (node$0.body = null),
        (node$0.id = null),
        (node$0.generator = false),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 16) | 0, node);
    node.params = deserializeFormalParameters(int32[pos32 + 6], node);
    node.returnType = deserializeOptionBoxTSTypeAnnotation((pos + 32) | 0, node);
    node.body = deserializeArrowFunctionBody((pos + 40) | 0, node);
    return node;
  },
  deserializeYieldExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("YieldExpression"),
      start,
      end,
      node = (
        (node$0.delegate = STATE.uint8[(pos + 12) | 0] !== 0),
        (node$0.argument = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.argument = deserializeOptionExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeClass = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode(ENUM_PAYLOADS[uint8[(pos + 136) | 0] + 16]),
      start,
      end,
      node = (
        (node$0.decorators = null),
        (node$0.id = null),
        (node$0.typeParameters = null),
        (node$0.superClass = null),
        (node$0.superTypeArguments = null),
        (node$0.implements = null),
        (node$0.body = null),
        (node$0.abstract = uint8[(pos + 137) | 0] !== 0),
        (node$0.declare = uint8[(pos + 138) | 0] !== 0),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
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
      node$0 = new AstNode("ClassBody"),
      start,
      end,
      node = (
        (node$0.body = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode(ENUM_PAYLOADS[uint8[(pos + 12) | 0] + 18]),
      start,
      end,
      node = (
        (node$0.decorators = null),
        (node$0.key = null),
        (node$0.value = null),
        (node$0.kind = ENUM_PAYLOADS[uint8[(pos + 13) | 0] + 22]),
        (node$0.computed = uint8[(pos + 40) | 0] < 64),
        (node$0.static = uint8[(pos + 14) | 0] !== 0),
        (node$0.override = uint8[(pos + 15) | 0] !== 0),
        (node$0.optional = uint8[(pos + 64) | 0] !== 0),
        (node$0.accessibility = ENUM_PAYLOADS[(uint8[(pos + 65) | 0] & 3) + 34]),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.decorators = deserializeVecDecorator((pos + 16) | 0, node);
    node.key = deserializePropertyKey((pos + 40) | 0, node);
    node.value = deserializeFunction(int32[pos32 + 14], node);
    return node;
  },
  deserializePropertyDefinition = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode(ENUM_PAYLOADS[uint8[(pos + 12) | 0] + 20]),
      start,
      end,
      node = (
        (node$0.decorators = null),
        (node$0.key = null),
        (node$0.typeAnnotation = null),
        (node$0.value = null),
        (node$0.computed = uint8[(pos + 40) | 0] < 64),
        (node$0.static = uint8[(pos + 13) | 0] !== 0),
        (node$0.declare = uint8[(pos + 14) | 0] !== 0),
        (node$0.override = uint8[(pos + 15) | 0] !== 0),
        (node$0.optional = uint8[(pos + 80) | 0] !== 0),
        (node$0.definite = uint8[(pos + 81) | 0] !== 0),
        (node$0.readonly = uint8[(pos + 82) | 0] !== 0),
        (node$0.accessibility = ENUM_PAYLOADS[(uint8[(pos + 83) | 0] & 3) + 34]),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.decorators = deserializeVecDecorator((pos + 16) | 0, node);
    node.key = deserializePropertyKey((pos + 40) | 0, node);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation((pos + 56) | 0, node);
    node.value = deserializeOptionExpression((pos + 64) | 0, node);
    return node;
  },
  deserializePrivateIdentifier = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("PrivateIdentifier"),
      start,
      end,
      node = (
        (node$0.name = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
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
      node$0 = new AstNode("StaticBlock"),
      start,
      end,
      node = (
        (node$0.body = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.body = deserializeVecStatement((pos + 16) | 0, node);
    return node;
  },
  deserializeAccessorProperty = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode(ENUM_PAYLOADS[uint8[(pos + 12) | 0] + 26]),
      start,
      end,
      node = (
        (node$0.decorators = null),
        (node$0.key = null),
        (node$0.typeAnnotation = null),
        (node$0.value = null),
        (node$0.computed = uint8[(pos + 40) | 0] < 64),
        (node$0.static = uint8[(pos + 13) | 0] !== 0),
        (node$0.override = uint8[(pos + 14) | 0] !== 0),
        (node$0.definite = uint8[(pos + 15) | 0] !== 0),
        (node$0.accessibility = ENUM_PAYLOADS[(uint8[(pos + 80) | 0] & 3) + 34]),
        (node$0.declare = false),
        (node$0.optional = false),
        (node$0.readonly = false),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.decorators = deserializeVecDecorator((pos + 16) | 0, node);
    node.key = deserializePropertyKey((pos + 40) | 0, node);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation((pos + 56) | 0, node);
    node.value = deserializeOptionExpression((pos + 64) | 0, node);
    return node;
  },
  deserializeImportExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ImportExpression"),
      start,
      end,
      node = (
        (node$0.source = null),
        (node$0.options = null),
        (node$0.phase = ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 28]),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.source = deserializeExpression((pos + 16) | 0, node);
    node.options = deserializeOptionExpression((pos + 32) | 0, node);
    return node;
  },
  deserializeImportDeclaration = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ImportDeclaration"),
      start,
      end,
      node = (
        (node$0.specifiers = null),
        (node$0.source = null),
        (node$0.phase = ENUM_PAYLOADS[uint8[(pos + 12) | 0] + 28]),
        (node$0.attributes = null),
        (node$0.importKind = ENUM_PAYLOADS[uint8[(pos + 13) | 0] + 47]),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("ImportSpecifier"),
      start,
      end,
      node = (
        (node$0.imported = null),
        (node$0.local = null),
        (node$0.importKind = ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47]),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.imported = deserializeModuleExportName((pos + 16) | 0, node);
    node.local = deserializeBindingIdentifier((pos + 72) | 0, node);
    return node;
  },
  deserializeImportDefaultSpecifier = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ImportDefaultSpecifier"),
      start,
      end,
      node = (
        (node$0.local = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.local = deserializeBindingIdentifier((pos + 16) | 0, node);
    return node;
  },
  deserializeImportNamespaceSpecifier = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ImportNamespaceSpecifier"),
      start,
      end,
      node = (
        (node$0.local = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.local = deserializeBindingIdentifier((pos + 16) | 0, node);
    return node;
  },
  deserializeImportAttribute = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ImportAttribute"),
      start,
      end,
      node = (
        (node$0.key = null),
        (node$0.value = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("ExportNamedDeclaration"),
      start,
      end,
      node = (
        (node$0.declaration = null),
        (node$0.specifiers = []),
        (node$0.source = null),
        (node$0.exportKind = null),
        (node$0.attributes = []),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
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
      node$0 = new AstNode("ExportNamedDeclaration"),
      start,
      end,
      node = (
        (node$0.declaration = null),
        (node$0.specifiers = null),
        (node$0.source = null),
        (node$0.exportKind = ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47]),
        (node$0.attributes = []),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.specifiers = deserializeVecExportSpecifier((pos + 16) | 0, node);
    return node;
  },
  deserializeExportFromDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ExportNamedDeclaration"),
      start,
      end,
      node = (
        (node$0.declaration = null),
        (node$0.specifiers = null),
        (node$0.source = null),
        (node$0.exportKind = ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47]),
        (node$0.attributes = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("ExportDefaultDeclaration"),
      start,
      end,
      node = (
        (node$0.declaration = null),
        (node$0.exportKind = "value"),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.declaration = deserializeExportDefaultDeclarationKind((pos + 16) | 0, node);
    return node;
  },
  deserializeExportAllDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("ExportAllDeclaration"),
      start,
      end,
      node = (
        (node$0.exported = null),
        (node$0.source = null),
        (node$0.attributes = null),
        (node$0.exportKind = ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47]),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("ExportSpecifier"),
      start,
      end,
      node = (
        (node$0.local = null),
        (node$0.exported = null),
        (node$0.exportKind = ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47]),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("V8IntrinsicExpression"),
      start,
      end,
      node = (
        (node$0.name = null),
        (node$0.arguments = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.name = deserializeIdentifierName((pos + 16) | 0, node);
    node.arguments = deserializeVecArgument((pos + 48) | 0, node);
    return node;
  },
  deserializeBooleanLiteral = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0,
      value = STATE.uint8[(pos + 12) | 0] !== 0,
      start = int32[pos32],
      end = int32[pos32 + 1],
      raw = start === 0 && end === 0 ? null : value + "";
    return (
      (node$0 = new AstNode("Literal")),
      (node$0.value = value),
      (node$0.raw = raw),
      (node$0.start = start),
      (node$0.end = end),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeNullLiteral = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0,
      start = int32[pos32],
      end = int32[pos32 + 1],
      raw = start === 0 && end === 0 ? null : "null";
    return (
      (node$0 = new AstNode("Literal")),
      (node$0.value = null),
      (node$0.raw = raw),
      (node$0.start = start),
      (node$0.end = end),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeNumericLiteral = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0,
      start = int32[pos32],
      end = int32[pos32 + 1],
      node = (
        (node$0 = new AstNode("Literal")),
        (node$0.value = STATE.float64[(pos >> 3) + 4]),
        (node$0.raw = null),
        (node$0.start = start),
        (node$0.end = end),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.raw = int32[pos32 + 4] === 0 ? null : STATE.sourceText.slice(start, end);
    return node;
  },
  deserializeStringLiteral = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0,
      start = int32[pos32],
      end = int32[pos32 + 1],
      node = (
        (node$0 = new AstNode("Literal")),
        (node$0.value = null),
        (node$0.raw = null),
        (node$0.start = start),
        (node$0.end = end),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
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
      node$0,
      start = int32[pos32],
      end = int32[pos32 + 1],
      strOffset,
      bigint =
        (strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0) >= 0
          ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
          : deserializeStrSlow((pos + 16) | 0),
      value = BigInt(bigint),
      node = (
        (node$0 = new AstNode("Literal")),
        (node$0.value = value),
        (node$0.raw = null),
        (node$0.bigint = bigint),
        (node$0.start = start),
        (node$0.end = end),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.raw = int32[pos32 + 8] === 0 ? null : STATE.sourceText.slice(start, end);
    return node;
  },
  deserializeRegExpLiteral = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0,
      regex = deserializeRegExp((pos + 16) | 0),
      start = int32[pos32],
      end = int32[pos32 + 1],
      value = null;
    try {
      value = new RegExp(regex.pattern, regex.flags);
    } catch {}
    var node = (
      (node$0 = new AstNode("Literal")),
      (node$0.value = value),
      (node$0.raw = null),
      (node$0.regex = regex),
      (node$0.start = start),
      (node$0.end = end),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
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
      node$0 = new AstNode("JSXElement"),
      start,
      end,
      node = (
        (node$0.openingElement = null),
        (node$0.children = null),
        (node$0.closingElement = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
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
      node$0 = new AstNode("JSXOpeningElement"),
      start,
      end,
      node = (
        (node$0.name = null),
        (node$0.typeArguments = null),
        (node$0.attributes = null),
        (node$0.selfClosing = false),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.name = deserializeJSXElementName((pos + 16) | 0, node);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0, node);
    node.attributes = deserializeVecJSXAttributeItem((pos + 40) | 0, node);
    return node;
  },
  deserializeJSXClosingElement = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("JSXClosingElement"),
      start,
      end,
      node = (
        (node$0.name = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.name = deserializeJSXElementName((pos + 16) | 0, node);
    return node;
  },
  deserializeJSXFragment = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("JSXFragment"),
      start,
      end,
      node = (
        (node$0.openingFragment = null),
        (node$0.children = null),
        (node$0.closingFragment = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.openingFragment = deserializeJSXOpeningFragment((pos + 16) | 0, node);
    node.children = deserializeVecJSXChild((pos + 32) | 0, node);
    node.closingFragment = deserializeJSXClosingFragment((pos + 56) | 0, node);
    return node;
  },
  deserializeJSXOpeningFragment = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("JSXOpeningFragment"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeJSXClosingFragment = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("JSXClosingFragment"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeJSXElementName = (enumPos, parent) => {
    var { int32 } = STATE,
      node$0,
      pos = int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeJSXIdentifier(pos, parent);
      case 1:
        var strOffset,
          start,
          end,
          ident = (
            (node$0 = new AstNode("JSXIdentifier")),
            (node$0.name = null),
            (node$0.start = start = int32[pos >> 2]),
            (node$0.end = end = int32[(pos >> 2) + 1]),
            (node$0.range = [start, end]),
            (node$0.parent = parent),
            node$0
          );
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
        return (
          (node$0 = new AstNode("JSXIdentifier")),
          (node$0.name = "this"),
          (node$0.start = start = int32[pos >> 2]),
          (node$0.end = end = int32[(pos >> 2) + 1]),
          (node$0.range = [start, end]),
          (node$0.parent = parent),
          node$0
        );
      default:
        return null;
    }
  },
  deserializeJSXNamespacedName = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("JSXNamespacedName"),
      start,
      end,
      node = (
        (node$0.namespace = null),
        (node$0.name = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.namespace = deserializeJSXIdentifier((pos + 16) | 0, node);
    node.name = deserializeJSXIdentifier((pos + 48) | 0, node);
    return node;
  },
  deserializeJSXMemberExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("JSXMemberExpression"),
      start,
      end,
      node = (
        (node$0.object = null),
        (node$0.property = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.object = deserializeJSXMemberExpressionObject((pos + 16) | 0, node);
    node.property = deserializeJSXIdentifier((pos + 32) | 0, node);
    return node;
  },
  deserializeJSXMemberExpressionObject = (enumPos, parent) => {
    var { int32 } = STATE,
      node$0,
      pos = int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        var strOffset,
          start,
          end,
          ident = (
            (node$0 = new AstNode("JSXIdentifier")),
            (node$0.name = null),
            (node$0.start = start = int32[pos >> 2]),
            (node$0.end = end = int32[(pos >> 2) + 1]),
            (node$0.range = [start, end]),
            (node$0.parent = parent),
            node$0
          );
        ident.name =
          (strOffset = (int32[(pos >> 2) + 4] - STATE.sourceStartPos) | 0) >= 0
            ? STATE.sourceTextLatin.substr(strOffset, int32[(pos >> 2) + 6])
            : deserializeStrSlow((pos + 16) | 0);
        return ident;
      case 1:
        return deserializeJSXMemberExpression(pos, parent);
      case 2:
        var start, end;
        return (
          (node$0 = new AstNode("JSXIdentifier")),
          (node$0.name = "this"),
          (node$0.start = start = int32[pos >> 2]),
          (node$0.end = end = int32[(pos >> 2) + 1]),
          (node$0.range = [start, end]),
          (node$0.parent = parent),
          node$0
        );
      default:
        return null;
    }
  },
  deserializeJSXExpressionContainer = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("JSXExpressionContainer"),
      start,
      end,
      node = (
        (node$0.expression = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("JSXEmptyExpression"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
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
      node$0 = new AstNode("JSXAttribute"),
      start,
      end,
      node = (
        (node$0.name = null),
        (node$0.value = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.name = deserializeJSXAttributeName((pos + 16) | 0, node);
    node.value = deserializeOptionJSXAttributeValue((pos + 32) | 0, node);
    return node;
  },
  deserializeJSXSpreadAttribute = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("JSXSpreadAttribute"),
      start,
      end,
      node = (
        (node$0.argument = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("JSXIdentifier"),
      start,
      end,
      node = (
        (node$0.name = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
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
      node$0 = new AstNode("JSXSpreadChild"),
      start,
      end,
      node = (
        (node$0.expression = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.expression = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeJSXText = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0,
      start = int32[pos32],
      end = int32[pos32 + 1],
      node = (
        (node$0 = new AstNode("JSXText")),
        (node$0.value = null),
        (node$0.raw = null),
        (node$0.start = start),
        (node$0.end = end),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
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
      node$0 = new AstNode("Identifier"),
      start,
      end,
      node = (
        (node$0.decorators = []),
        (node$0.name = "this"),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation((pos + 24) | 0, node);
    return node;
  },
  deserializeTSEnumDeclaration = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSEnumDeclaration"),
      start,
      end,
      node = (
        (node$0.id = null),
        (node$0.body = null),
        (node$0.const = uint8[(pos + 12) | 0] !== 0),
        (node$0.declare = uint8[(pos + 13) | 0] !== 0),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.id = deserializeBindingIdentifier((pos + 16) | 0, node);
    node.body = deserializeTSEnumBody((pos + 48) | 0, node);
    return node;
  },
  deserializeTSEnumBody = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSEnumBody"),
      start,
      end,
      node = (
        (node$0.members = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.members = deserializeVecTSEnumMember((pos + 16) | 0, node);
    return node;
  },
  deserializeTSEnumMember = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSEnumMember"),
      start,
      end,
      node = (
        (node$0.id = null),
        (node$0.initializer = null),
        (node$0.computed = STATE.uint8[(pos + 16) | 0] >= 2),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("TSTypeAnnotation"),
      start,
      end,
      node = (
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.typeAnnotation = deserializeTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeTSLiteralType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSLiteralType"),
      start,
      end,
      node = (
        (node$0.literal = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("TSConditionalType"),
      start,
      end,
      node = (
        (node$0.checkType = null),
        (node$0.extendsType = null),
        (node$0.trueType = null),
        (node$0.falseType = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.checkType = deserializeTSType((pos + 16) | 0, node);
    node.extendsType = deserializeTSType((pos + 32) | 0, node);
    node.trueType = deserializeTSType((pos + 48) | 0, node);
    node.falseType = deserializeTSType((pos + 64) | 0, node);
    return node;
  },
  deserializeTSUnionType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSUnionType"),
      start,
      end,
      node = (
        (node$0.types = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.types = deserializeVecTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeTSIntersectionType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSIntersectionType"),
      start,
      end,
      node = (
        (node$0.types = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.types = deserializeVecTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeTSParenthesizedType = (pos, parent) => deserializeTSType((pos + 16) | 0, parent),
  deserializeTSTypeOperator = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSTypeOperator"),
      start,
      end,
      node = (
        (node$0.operator = ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 31]),
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.typeAnnotation = deserializeTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeTSArrayType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSArrayType"),
      start,
      end,
      node = (
        (node$0.elementType = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.elementType = deserializeTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeTSIndexedAccessType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSIndexedAccessType"),
      start,
      end,
      node = (
        (node$0.objectType = null),
        (node$0.indexType = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.objectType = deserializeTSType((pos + 16) | 0, node);
    node.indexType = deserializeTSType((pos + 32) | 0, node);
    return node;
  },
  deserializeTSTupleType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSTupleType"),
      start,
      end,
      node = (
        (node$0.elementTypes = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.elementTypes = deserializeVecTSTupleElement((pos + 16) | 0, node);
    return node;
  },
  deserializeTSNamedTupleMember = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSNamedTupleMember"),
      start,
      end,
      node = (
        (node$0.label = null),
        (node$0.elementType = null),
        (node$0.optional = STATE.uint8[(pos + 12) | 0] !== 0),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.label = deserializeIdentifierName((pos + 16) | 0, node);
    node.elementType = deserializeTSTupleElement((pos + 48) | 0, node);
    return node;
  },
  deserializeTSOptionalType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSOptionalType"),
      start,
      end,
      node = (
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.typeAnnotation = deserializeTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeTSRestType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSRestType"),
      start,
      end,
      node = (
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("TSAnyKeyword"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSStringKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSStringKeyword"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSBooleanKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSBooleanKeyword"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSNumberKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSNumberKeyword"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSNeverKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSNeverKeyword"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSIntrinsicKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSIntrinsicKeyword"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSUnknownKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSUnknownKeyword"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSNullKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSNullKeyword"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSUndefinedKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSUndefinedKeyword"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSVoidKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSVoidKeyword"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSSymbolKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSSymbolKeyword"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSThisType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSThisType"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSObjectKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSObjectKeyword"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSBigIntKeyword = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSBigIntKeyword"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSTypeReference = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSTypeReference"),
      start,
      end,
      node = (
        (node$0.typeName = null),
        (node$0.typeArguments = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("TSQualifiedName"),
      start,
      end,
      node = (
        (node$0.left = null),
        (node$0.right = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.left = deserializeTSTypeName((pos + 16) | 0, node);
    node.right = deserializeIdentifierName((pos + 32) | 0, node);
    return node;
  },
  deserializeTSTypeParameterInstantiation = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSTypeParameterInstantiation"),
      start,
      end,
      node = (
        (node$0.params = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.params = deserializeVecTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeTSTypeParameter = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSTypeParameter"),
      start,
      end,
      node = (
        (node$0.name = null),
        (node$0.constraint = null),
        (node$0.default = null),
        (node$0.in = uint8[(pos + 12) | 0] !== 0),
        (node$0.out = uint8[(pos + 13) | 0] !== 0),
        (node$0.const = uint8[(pos + 14) | 0] !== 0),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.name = deserializeBindingIdentifier((pos + 16) | 0, node);
    node.constraint = deserializeOptionTSType((pos + 48) | 0, node);
    node.default = deserializeOptionTSType((pos + 64) | 0, node);
    return node;
  },
  deserializeTSTypeParameterDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSTypeParameterDeclaration"),
      start,
      end,
      node = (
        (node$0.params = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.params = deserializeVecTSTypeParameter((pos + 16) | 0, node);
    return node;
  },
  deserializeTSTypeAliasDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSTypeAliasDeclaration"),
      start,
      end,
      node = (
        (node$0.id = null),
        (node$0.typeParameters = null),
        (node$0.typeAnnotation = null),
        (node$0.declare = STATE.uint8[(pos + 72) | 0] !== 0),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.id = deserializeBindingIdentifier((pos + 16) | 0, node);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 48) | 0, node);
    node.typeAnnotation = deserializeTSType((pos + 56) | 0, node);
    return node;
  },
  deserializeTSClassImplements = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSClassImplements"),
      start,
      end,
      node = (
        (node$0.expression = null),
        (node$0.typeArguments = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
      expression = deserializeTSTypeName((pos + 16) | 0, node);
    if (STATE.uint8[(pos + 16) | 0] === 1) {
      var object = expression.left,
        { right } = expression,
        // Not called `start` and `end`, as the struct's deserializer has vars of those names
        memberStart,
        memberEnd,
        previous = (expression = (
          (node$0 = new AstNode("MemberExpression")),
          (node$0.object = object),
          (node$0.property = right),
          (node$0.optional = false),
          (node$0.computed = false),
          (node$0.start = memberStart = expression.start),
          (node$0.end = memberEnd = expression.end),
          (node$0.range = [memberStart, memberEnd]),
          (node$0.parent = node),
          node$0
        )),
        left;
      right.parent = previous;
      for (;;) {
        if (object.type !== "TSQualifiedName") {
          object.parent = previous;
          break;
        }
        left = object.left;
        right = object.right;
        previous = previous.object = (
          (node$0 = new AstNode("MemberExpression")),
          (node$0.object = left),
          (node$0.property = right),
          (node$0.optional = false),
          (node$0.computed = false),
          (node$0.start = memberStart = object.start),
          (node$0.end = memberEnd = object.end),
          (node$0.range = [memberStart, memberEnd]),
          (node$0.parent = previous),
          node$0
        );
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
      node$0 = new AstNode("TSInterfaceDeclaration"),
      start,
      end,
      node = (
        (node$0.id = null),
        (node$0.typeParameters = null),
        (node$0.extends = null),
        (node$0.body = null),
        (node$0.declare = STATE.uint8[(pos + 88) | 0] !== 0),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.id = deserializeBindingIdentifier((pos + 16) | 0, node);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 48) | 0, node);
    node.extends = deserializeVecTSInterfaceHeritage((pos + 56) | 0, node);
    node.body = deserializeTSInterfaceBody(int32[pos32 + 20], node);
    return node;
  },
  deserializeTSInterfaceBody = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSInterfaceBody"),
      start,
      end,
      node = (
        (node$0.body = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.body = deserializeVecTSSignature((pos + 16) | 0, node);
    return node;
  },
  deserializeTSPropertySignature = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSPropertySignature"),
      start,
      end,
      node = (
        (node$0.computed = uint8[(pos + 16) | 0] < 64),
        (node$0.optional = uint8[(pos + 12) | 0] !== 0),
        (node$0.readonly = uint8[(pos + 13) | 0] !== 0),
        (node$0.key = null),
        (node$0.typeAnnotation = null),
        (node$0.accessibility = null),
        (node$0.static = false),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("TSIndexSignature"),
      start,
      end,
      node = (
        (node$0.parameters = null),
        (node$0.typeAnnotation = null),
        (node$0.readonly = uint8[(pos + 12) | 0] !== 0),
        (node$0.static = uint8[(pos + 13) | 0] !== 0),
        (node$0.accessibility = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.parameters = [deserializeTSIndexSignatureName((pos + 16) | 0, node)];
    node.typeAnnotation = deserializeTSTypeAnnotation(int32[pos32 + 14], node);
    return node;
  },
  deserializeTSCallSignatureDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSCallSignatureDeclaration"),
      start,
      end,
      node = (
        (node$0.typeParameters = null),
        (node$0.params = null),
        (node$0.returnType = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("TSMethodSignature"),
      start,
      end,
      node = (
        (node$0.key = null),
        (node$0.computed = uint8[(pos + 16) | 0] < 64),
        (node$0.optional = uint8[(pos + 64) | 0] !== 0),
        (node$0.kind = ENUM_PAYLOADS[uint8[(pos + 65) | 0] + 38]),
        (node$0.typeParameters = null),
        (node$0.params = null),
        (node$0.returnType = null),
        (node$0.accessibility = null),
        (node$0.readonly = false),
        (node$0.static = false),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("TSConstructSignatureDeclaration"),
      start,
      end,
      node = (
        (node$0.typeParameters = null),
        (node$0.params = null),
        (node$0.returnType = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 16) | 0, node);
    node.params = deserializeFormalParameters(int32[pos32 + 6], node);
    node.returnType = deserializeOptionBoxTSTypeAnnotation((pos + 32) | 0, node);
    return node;
  },
  deserializeTSIndexSignatureName = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("Identifier"),
      start,
      end,
      node = (
        (node$0.decorators = []),
        (node$0.name = null),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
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
      node$0 = new AstNode("TSInterfaceHeritage"),
      start,
      end,
      node = (
        (node$0.expression = null),
        (node$0.typeArguments = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
      expression = deserializeTSTypeName((pos + 16) | 0, node);
    if (STATE.uint8[(pos + 16) | 0] === 1) {
      var object = expression.left,
        { right } = expression,
        // Not called `start` and `end`, as the struct's deserializer has vars of those names
        memberStart,
        memberEnd,
        previous = (expression = (
          (node$0 = new AstNode("MemberExpression")),
          (node$0.object = object),
          (node$0.property = right),
          (node$0.optional = false),
          (node$0.computed = false),
          (node$0.start = memberStart = expression.start),
          (node$0.end = memberEnd = expression.end),
          (node$0.range = [memberStart, memberEnd]),
          (node$0.parent = node),
          node$0
        )),
        left;
      right.parent = previous;
      for (;;) {
        if (object.type !== "TSQualifiedName") {
          object.parent = previous;
          break;
        }
        left = object.left;
        right = object.right;
        previous = previous.object = (
          (node$0 = new AstNode("MemberExpression")),
          (node$0.object = left),
          (node$0.property = right),
          (node$0.optional = false),
          (node$0.computed = false),
          (node$0.start = memberStart = object.start),
          (node$0.end = memberEnd = object.end),
          (node$0.range = [memberStart, memberEnd]),
          (node$0.parent = previous),
          node$0
        );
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
      node$0 = new AstNode("TSTypePredicate"),
      start,
      end,
      node = (
        (node$0.parameterName = null),
        (node$0.asserts = STATE.uint8[(pos + 12) | 0] !== 0),
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0,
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
      node = (
        attributes === null
          ? body === null
            ? ((node$0 = new AstNode("TSModuleDeclaration")), (node$0.id = id))
            : (
                (node$0 = new AstNode("TSModuleDeclaration")),
                (node$0.id = id),
                (node$0.body = body)
              )
          : (
              (node$0 = new AstNode("TSModuleDeclaration")),
              (node$0.id = id),
              (node$0.attributes = attributes),
              body !== null && (node$0.body = body)
            ),
        (node$0.kind = "module"),
        (node$0.declare = declare),
        (node$0.global = false),
        (node$0.start = start),
        (node$0.end = end),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    id.parent = node;
    if (attributes !== null) for (var attribute of attributes) attribute.parent = node;
    body !== null && (body.parent = node);
    return node;
  },
  deserializeTSNamespaceDeclaration = (pos, parent) => {
    var { int32, uint8 } = STATE,
      pos32 = pos >> 2,
      node$0,
      start = int32[pos32],
      end = int32[pos32 + 1],
      declare = uint8[(pos + 65) | 0] !== 0,
      // `id` and `body` are deserialized before creating the node, so the node can't be passed
      // to their deserializers as `parent`. Their `parent` is set afterwards instead.
      body = deserializeTSNamespaceDeclarationBody((pos + 48) | 0, parent),
      id = deserializeBindingIdentifier((pos + 16) | 0, parent),
      node;
    if (uint8[(pos + 48) | 0] === 1) {
      node = (
        (node$0 = new AstNode("TSModuleDeclaration")),
        (node$0.id = id),
        (node$0.body = body),
        (node$0.kind = ENUM_PAYLOADS[uint8[(pos + 64) | 0] + 41]),
        (node$0.declare = declare),
        (node$0.global = false),
        (node$0.start = start),
        (node$0.end = end),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
      id.parent = body.parent = node;
    } else {
      // Nested namespace e.g. `namespace X.Y {}`
      node = (
        (node$0 = new AstNode("TSModuleDeclaration")),
        (node$0.id = null),
        (node$0.body = null),
        (node$0.kind = ENUM_PAYLOADS[uint8[(pos + 64) | 0] + 41]),
        (node$0.declare = declare),
        (node$0.global = false),
        (node$0.start = start),
        (node$0.end = end),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
      var innerId = body.id;
      if (innerId.type === "Identifier") {
        var outerId = (node.id = (
          (node$0 = new AstNode("TSQualifiedName")),
          (node$0.left = id),
          (node$0.right = innerId),
          (node$0.start = start = id.start),
          (node$0.end = end = innerId.end),
          (node$0.range = [start, end]),
          (node$0.parent = node),
          node$0
        ));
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
            (
              (node$0 = new AstNode("TSQualifiedName")),
              (node$0.left = id),
              (node$0.right = right),
              (node$0.start = start),
              (node$0.end = end = right.end),
              (node$0.range = [start, end]),
              (node$0.parent = innerId),
              node$0
            );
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
      node$0 = new AstNode("TSModuleDeclaration"),
      start,
      end,
      node = (
        (node$0.id = null),
        (node$0.body = null),
        (node$0.kind = "global"),
        (node$0.declare = STATE.uint8[(pos + 88) | 0] !== 0),
        (node$0.global = true),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      ),
      keywordStart,
      keywordEnd;
    node.id = (
      (node$0 = new AstNode("Identifier")),
      (node$0.decorators = []),
      (node$0.name = "global"),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = keywordStart = int32[pos32 + 4]),
      (node$0.end = keywordEnd = int32[pos32 + 5]),
      (node$0.range = [keywordStart, keywordEnd]),
      (node$0.parent = node),
      node$0
    );
    node.body = deserializeTSModuleBlock((pos + 24) | 0, node);
    return node;
  },
  deserializeTSModuleBlock = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSModuleBlock"),
      start,
      end,
      node = (
        (node$0.body = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("TSTypeLiteral"),
      start,
      end,
      node = (
        (node$0.members = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.members = deserializeVecTSSignature((pos + 16) | 0, node);
    return node;
  },
  deserializeTSInferType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSInferType"),
      start,
      end,
      node = (
        (node$0.typeParameter = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.typeParameter = deserializeTSTypeParameter(int32[pos32 + 4], node);
    return node;
  },
  deserializeTSTypeQuery = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSTypeQuery"),
      start,
      end,
      node = (
        (node$0.exprName = null),
        (node$0.typeArguments = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("TSImportType"),
      start,
      end,
      node = (
        (node$0.source = null),
        (node$0.options = null),
        (node$0.qualifier = null),
        (node$0.typeArguments = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("TSQualifiedName"),
      start,
      end,
      node = (
        (node$0.left = null),
        (node$0.right = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.left = deserializeTSImportTypeQualifier((pos + 16) | 0, node);
    node.right = deserializeIdentifierName((pos + 32) | 0, node);
    return node;
  },
  deserializeTSFunctionType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSFunctionType"),
      start,
      end,
      node = (
        (node$0.typeParameters = null),
        (node$0.params = null),
        (node$0.returnType = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("TSConstructorType"),
      start,
      end,
      node = (
        (node$0.abstract = STATE.uint8[(pos + 40) | 0] !== 0),
        (node$0.typeParameters = null),
        (node$0.params = null),
        (node$0.returnType = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 16) | 0, node);
    node.params = deserializeFormalParameters(int32[pos32 + 6], node);
    node.returnType = deserializeTSTypeAnnotation(int32[pos32 + 8], node);
    return node;
  },
  deserializeTSMappedType = (pos, parent) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node$0,
      start,
      end,
      optional = ENUM_PAYLOADS[(uint8[(pos + 96) | 0] & 3) + 43];
    optional === null && (optional = false);
    var node = (
      (node$0 = new AstNode("TSMappedType")),
      (node$0.key = null),
      (node$0.constraint = null),
      (node$0.nameType = null),
      (node$0.typeAnnotation = null),
      (node$0.optional = optional),
      (node$0.readonly = ENUM_PAYLOADS[(uint8[(pos + 97) | 0] & 3) + 43]),
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
    node.key = deserializeBindingIdentifier((pos + 16) | 0, node);
    node.constraint = deserializeTSType((pos + 48) | 0, node);
    node.nameType = deserializeOptionTSType((pos + 64) | 0, node);
    node.typeAnnotation = deserializeOptionTSType((pos + 80) | 0, node);
    return node;
  },
  deserializeTSTemplateLiteralType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSTemplateLiteralType"),
      start,
      end,
      node = (
        (node$0.quasis = null),
        (node$0.types = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.quasis = deserializeVecTemplateElement((pos + 16) | 0, node);
    node.types = deserializeVecTSType((pos + 40) | 0, node);
    return node;
  },
  deserializeTSAsExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSAsExpression"),
      start,
      end,
      node = (
        (node$0.expression = null),
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.expression = deserializeExpression((pos + 16) | 0, node);
    node.typeAnnotation = deserializeTSType((pos + 32) | 0, node);
    return node;
  },
  deserializeTSSatisfiesExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSSatisfiesExpression"),
      start,
      end,
      node = (
        (node$0.expression = null),
        (node$0.typeAnnotation = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.expression = deserializeExpression((pos + 16) | 0, node);
    node.typeAnnotation = deserializeTSType((pos + 32) | 0, node);
    return node;
  },
  deserializeTSTypeAssertion = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSTypeAssertion"),
      start,
      end,
      node = (
        (node$0.typeAnnotation = null),
        (node$0.expression = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.typeAnnotation = deserializeTSType((pos + 16) | 0, node);
    node.expression = deserializeExpression((pos + 32) | 0, node);
    return node;
  },
  deserializeTSImportEqualsDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSImportEqualsDeclaration"),
      start,
      end,
      node = (
        (node$0.id = null),
        (node$0.moduleReference = null),
        (node$0.importKind = ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47]),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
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
      node$0 = new AstNode("TSExternalModuleReference"),
      start,
      end,
      node = (
        (node$0.expression = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.expression = deserializeStringLiteral((pos + 16) | 0, node);
    return node;
  },
  deserializeTSNonNullExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSNonNullExpression"),
      start,
      end,
      node = (
        (node$0.expression = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.expression = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeDecorator = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("Decorator"),
      start,
      end,
      node = (
        (node$0.expression = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.expression = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeTSExportAssignment = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSExportAssignment"),
      start,
      end,
      node = (
        (node$0.expression = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.expression = deserializeExpression((pos + 16) | 0, node);
    return node;
  },
  deserializeTSNamespaceExportDeclaration = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSNamespaceExportDeclaration"),
      start,
      end,
      node = (
        (node$0.id = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.id = deserializeIdentifierName((pos + 16) | 0, node);
    return node;
  },
  deserializeTSInstantiationExpression = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSInstantiationExpression"),
      start,
      end,
      node = (
        (node$0.expression = null),
        (node$0.typeArguments = null),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.expression = deserializeExpression((pos + 16) | 0, node);
    node.typeArguments = deserializeTSTypeParameterInstantiation(int32[pos32 + 8], node);
    return node;
  },
  deserializeJSDocNullableType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSJSDocNullableType"),
      start,
      end,
      node = (
        (node$0.typeAnnotation = null),
        (node$0.postfix = STATE.uint8[(pos + 12) | 0] !== 0),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.typeAnnotation = deserializeTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeJSDocNonNullableType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSJSDocNonNullableType"),
      start,
      end,
      node = (
        (node$0.typeAnnotation = null),
        (node$0.postfix = STATE.uint8[(pos + 12) | 0] !== 0),
        (node$0.start = start = int32[pos32]),
        (node$0.end = end = int32[pos32 + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0
      );
    node.typeAnnotation = deserializeTSType((pos + 16) | 0, node);
    return node;
  },
  deserializeJSDocUnknownType = (pos, parent) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node$0 = new AstNode("TSJSDocUnknownType"),
      start,
      end;
    return (
      (node$0.start = start = int32[pos32]),
      (node$0.end = end = int32[pos32 + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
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
    STATE.uint8[pos] === 2 ? null : deserializeTSImportTypeQualifier(pos, parent);
