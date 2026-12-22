// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/raw_transfer.rs`.

import { tokens, initTokens } from "../plugins/tokens.js";
import { comments, initComments } from "../plugins/comments.js";
import { computeLoc } from "../plugins/location.js";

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

const AstNode = class {
  #loc = null;
  constructor(type) {
    this.type = type;
  }
  static {
    delete this.prototype.constructor;
    Object.defineProperty(this.prototype, "loc", {
      // Note: Not configurable
      get() {
        let loc = this.#loc;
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
    let node$0,
      start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1];
    node$0 = parent =
      ((node$0 = new AstNode("Program")),
      (node$0.body = null),
      (node$0.sourceType = deserializeModuleKind(pos + 145)),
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
      node$0);
    start = deserializeVecDirective(pos + 88);
    node$0.body = deserializeVecStatement(pos + 112, start);
    parent = null;
    return node$0;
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
    let node$0, start;
    start = int32[(pos >> 2) + 4];
    let nameStrLen = int32[(pos >> 2) + 6];
    return (
      (node$0 = new AstNode("Identifier")),
      (node$0.decorators = []),
      (node$0.name =
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, nameStrLen)
          : deserializeStrSlow(start, nameStrLen)),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeIdentifierReference = (pos) => {
    let node$0, start;
    start = int32[(pos >> 2) + 4];
    let nameStrLen = int32[(pos >> 2) + 6];
    return (
      (node$0 = new AstNode("Identifier")),
      (node$0.decorators = []),
      (node$0.name =
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, nameStrLen)
          : deserializeStrSlow(start, nameStrLen)),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeBindingIdentifier = (pos) => {
    let node$0, start;
    start = int32[(pos >> 2) + 4];
    let nameStrLen = int32[(pos >> 2) + 6];
    return (
      (node$0 = new AstNode("Identifier")),
      (node$0.decorators = []),
      (node$0.name =
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, nameStrLen)
          : deserializeStrSlow(start, nameStrLen)),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeLabelIdentifier = (pos) => {
    let node$0, start;
    start = int32[(pos >> 2) + 4];
    let nameStrLen = int32[(pos >> 2) + 6];
    return (
      (node$0 = new AstNode("Identifier")),
      (node$0.decorators = []),
      (node$0.name =
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, nameStrLen)
          : deserializeStrSlow(start, nameStrLen)),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeThisExpression = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("ThisExpression")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeArrayExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ArrayExpression")),
      (node$0.elements = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.elements = deserializeVecArrayExpressionElement(pos + 16);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ObjectExpression")),
      (node$0.properties = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.properties = deserializeVecObjectPropertyKind(pos + 16);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("Property")),
      (node$0.kind = "init"),
      (node$0.key = null),
      (node$0.value = null),
      (node$0.method = false),
      (node$0.shorthand = uint8[pos + 12] === 1),
      (node$0.computed = uint8[pos + 16] < 64),
      (node$0.optional = false),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.key = deserializePropertyKey(pos + 16);
    node$0.value = deserializeExpression(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeObjectMethodProperty = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("Property")),
      (node$0.kind = deserializeObjectMethodKind(pos + 12)),
      (node$0.key = null),
      (node$0.value = null),
      (node$0.method = uint8[pos + 12] === 0),
      (node$0.shorthand = false),
      (node$0.computed = uint8[pos + 16] < 64),
      (node$0.optional = false),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.key = deserializePropertyKey(pos + 16);
    node$0.value = deserializeFunction(int32[(pos >> 2) + 8]);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TemplateLiteral")),
      (node$0.quasis = null),
      (node$0.expressions = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.quasis = deserializeVecTemplateElement(pos + 16);
    node$0.expressions = deserializeVecExpression(pos + 40);
    parent = previousParent;
    return node$0;
  },
  deserializeTaggedTemplateExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TaggedTemplateExpression")),
      (node$0.tag = null),
      (node$0.typeArguments = null),
      (node$0.quasi = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.tag = deserializeExpression(pos + 16);
    node$0.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    node$0.quasi = deserializeTemplateLiteral(pos + 40);
    parent = previousParent;
    return node$0;
  },
  deserializeTemplateElement = (pos) => {
    let tail = uint8[pos + 12] === 1,
      start = int32[pos >> 2] - 1,
      end = int32[(pos >> 2) + 1] + 2 - tail,
      value = deserializeTemplateElementValue(pos + 16);
    return (
      (pos = new AstNode("TemplateElement")),
      (pos.value = value),
      (pos.tail = tail),
      (pos.start = start),
      (pos.end = end),
      (pos.range = [start, end]),
      (pos.parent = parent),
      pos
    );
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("MemberExpression")),
      (node$0.object = null),
      (node$0.property = null),
      (node$0.optional = uint8[pos + 12] === 1),
      (node$0.computed = true),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.object = deserializeExpression(pos + 16);
    node$0.property = deserializeExpression(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeStaticMemberExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("MemberExpression")),
      (node$0.object = null),
      (node$0.property = null),
      (node$0.optional = uint8[pos + 12] === 1),
      (node$0.computed = false),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.object = deserializeExpression(pos + 16);
    node$0.property = deserializeIdentifierName(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializePrivateFieldExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("MemberExpression")),
      (node$0.object = null),
      (node$0.property = null),
      (node$0.optional = uint8[pos + 12] === 1),
      (node$0.computed = false),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.object = deserializeExpression(pos + 16);
    node$0.property = deserializePrivateIdentifier(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeCallExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("CallExpression")),
      (node$0.callee = null),
      (node$0.typeArguments = null),
      (node$0.arguments = null),
      (node$0.optional = uint8[pos + 12] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.callee = deserializeExpression(pos + 16);
    node$0.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    node$0.arguments = deserializeVecArgument(pos + 40);
    parent = previousParent;
    return node$0;
  },
  deserializeNewExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("NewExpression")),
      (node$0.callee = null),
      (node$0.typeArguments = null),
      (node$0.arguments = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.callee = deserializeExpression(pos + 16);
    node$0.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    node$0.arguments = deserializeVecArgument(pos + 40);
    parent = previousParent;
    return node$0;
  },
  deserializeImportMeta = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    start = parent =
      ((node$0 = new AstNode("MetaProperty")),
      (node$0.meta = null),
      (node$0.property = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    end = int32[pos >> 2];
    let importEnd = int32[(pos >> 2) + 1] === 0 ? 0 : end + 6;
    end =
      ((node$0 = new AstNode("Identifier")),
      (node$0.decorators = []),
      (node$0.name = "import"),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = end),
      (node$0.end = importEnd),
      (node$0.range = [end, importEnd]),
      (node$0.parent = parent),
      node$0);
    pos = int32[(pos >> 2) + 1];
    importEnd = pos === 0 ? 0 : pos - 4;
    pos =
      ((node$0 = new AstNode("Identifier")),
      (node$0.decorators = []),
      (node$0.name = "meta"),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = importEnd),
      (node$0.end = pos),
      (node$0.range = [importEnd, pos]),
      (node$0.parent = parent),
      node$0);
    start.meta = end;
    start.property = pos;
    parent = previousParent;
    return start;
  },
  deserializeNewTarget = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    start = parent =
      ((node$0 = new AstNode("MetaProperty")),
      (node$0.meta = null),
      (node$0.property = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    end = int32[pos >> 2];
    let newEnd = int32[(pos >> 2) + 1] === 0 ? 0 : end + 3;
    end =
      ((node$0 = new AstNode("Identifier")),
      (node$0.decorators = []),
      (node$0.name = "new"),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = end),
      (node$0.end = newEnd),
      (node$0.range = [end, newEnd]),
      (node$0.parent = parent),
      node$0);
    pos = int32[(pos >> 2) + 1];
    newEnd = pos === 0 ? 0 : pos - 6;
    pos =
      ((node$0 = new AstNode("Identifier")),
      (node$0.decorators = []),
      (node$0.name = "target"),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = newEnd),
      (node$0.end = pos),
      (node$0.range = [newEnd, pos]),
      (node$0.parent = parent),
      node$0);
    start.meta = end;
    start.property = pos;
    parent = previousParent;
    return start;
  },
  deserializeSpreadElement = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("SpreadElement")),
      (node$0.argument = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("UpdateExpression")),
      (node$0.operator = deserializeUpdateOperator(pos + 12)),
      (node$0.prefix = uint8[pos + 13] === 1),
      (node$0.argument = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.argument = deserializeSimpleAssignmentTarget(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeUnaryExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("UnaryExpression")),
      (node$0.operator = deserializeUnaryOperator(pos + 12)),
      (node$0.argument = null),
      (node$0.prefix = true),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeBinaryExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("BinaryExpression")),
      (node$0.left = null),
      (node$0.operator = deserializeBinaryOperator(pos + 12)),
      (node$0.right = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.left = deserializeExpression(pos + 16);
    node$0.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializePrivateInExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("BinaryExpression")),
      (node$0.left = null),
      (node$0.operator = "in"),
      (node$0.right = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.left = deserializePrivateIdentifier(pos + 16);
    node$0.right = deserializeExpression(pos + 48);
    parent = previousParent;
    return node$0;
  },
  deserializeLogicalExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("LogicalExpression")),
      (node$0.left = null),
      (node$0.operator = deserializeLogicalOperator(pos + 12)),
      (node$0.right = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.left = deserializeExpression(pos + 16);
    node$0.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeConditionalExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ConditionalExpression")),
      (node$0.test = null),
      (node$0.consequent = null),
      (node$0.alternate = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.test = deserializeExpression(pos + 16);
    node$0.consequent = deserializeExpression(pos + 32);
    node$0.alternate = deserializeExpression(pos + 48);
    parent = previousParent;
    return node$0;
  },
  deserializeAssignmentExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("AssignmentExpression")),
      (node$0.operator = deserializeAssignmentOperator(pos + 12)),
      (node$0.left = null),
      (node$0.right = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.left = deserializeAssignmentTarget(pos + 16);
    node$0.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ArrayPattern")),
      (node$0.decorators = []),
      (node$0.elements = null),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    start = deserializeVecArrayAssignmentTargetElement(pos + 16);
    pos = deserializeOptionBoxAssignmentTargetRest(pos + 40);
    pos !== null && start.push(pos);
    node$0.elements = start;
    parent = previousParent;
    return node$0;
  },
  deserializeObjectAssignmentTarget = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ObjectPattern")),
      (node$0.decorators = []),
      (node$0.properties = null),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    start = deserializeVecAssignmentTargetProperty(pos + 16);
    pos = deserializeOptionBoxAssignmentTargetRest(pos + 40);
    pos !== null && start.push(pos);
    node$0.properties = start;
    parent = previousParent;
    return node$0;
  },
  deserializeAssignmentTargetRest = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("RestElement")),
      (node$0.decorators = []),
      (node$0.argument = null),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.value = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.argument = deserializeAssignmentTarget(pos + 16);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("AssignmentPattern")),
      (node$0.decorators = []),
      (node$0.left = null),
      (node$0.right = null),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.left = deserializeAssignmentTarget(pos + 16);
    node$0.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      previousParent = parent,
      node = (parent =
        ((node$0 = new AstNode("Property")),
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
        node$0)),
      key = deserializeIdentifierReference(pos + 16),
      // Clone `key`
      keyStart,
      keyEnd;
    node$0 =
      ((node$0 = new AstNode("Identifier")),
      (node$0.decorators = []),
      (node$0.name = key.name),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = keyStart = key.start),
      (node$0.end = keyEnd = key.end),
      (node$0.range = [keyStart, keyEnd]),
      (node$0.parent = parent),
      node$0);
    pos = deserializeOptionExpression(pos + 48);
    if (pos !== null) {
      keyStart = node$0;
      node$0 =
        ((node$0 = new AstNode("AssignmentPattern")),
        (node$0.decorators = []),
        (node$0.left = keyStart),
        (node$0.right = pos),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.start = start),
        (node$0.end = end),
        (node$0.range = [start, end]),
        (node$0.parent = parent),
        node$0);
      keyStart.parent = node$0;
      pos.parent = node$0;
    }
    node.key = key;
    node.value = node$0;
    parent = previousParent;
    return node;
  },
  deserializeAssignmentTargetPropertyProperty = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("Property")),
      (node$0.kind = "init"),
      (node$0.key = null),
      (node$0.value = null),
      (node$0.method = false),
      (node$0.shorthand = false),
      (node$0.computed = uint8[pos + 16] < 64),
      (node$0.optional = false),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.key = deserializePropertyKey(pos + 16);
    node$0.value = deserializeAssignmentTargetMaybeDefault(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeSequenceExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("SequenceExpression")),
      (node$0.expressions = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.expressions = deserializeVecExpression(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeSuper = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("Super")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeAwaitExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("AwaitExpression")),
      (node$0.argument = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeChainExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ChainExpression")),
      (node$0.expression = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.expression = deserializeChainElement(pos + 16);
    parent = previousParent;
    return node$0;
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
    pos = deserializeExpression(pos + 16);
    return pos;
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
    let node$0, start, end;
    start = int32[(pos >> 2) + 16];
    end = int32[(pos >> 2) + 18];
    let previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ExpressionStatement")),
      (node$0.expression = null),
      (node$0.directive =
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, end)
          : deserializeStrSlow(start, end)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.expression = deserializeStringLiteral(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeBlockStatement = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("BlockStatement")),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.body = deserializeVecStatement(pos + 16);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("VariableDeclaration")),
      (node$0.kind = deserializeVariableDeclarationKind(pos + 12)),
      (node$0.declarations = null),
      (node$0.declare = uint8[pos + 13] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.declarations = deserializeVecVariableDeclarator(pos + 16);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("VariableDeclarator")),
      (node$0.id = null),
      (node$0.init = null),
      (node$0.definite = uint8[pos + 12] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    start = deserializeBindingPattern(pos + 16);
    {
      end = parent;
      parent = start;
      let typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 32);
      if (typeAnnotation !== null) {
        start.typeAnnotation = typeAnnotation;
        start.range[1] = start.end = typeAnnotation.end;
      }
      parent = end;
    }
    node$0.id = start;
    node$0.init = deserializeOptionExpression(pos + 40);
    parent = previousParent;
    return node$0;
  },
  deserializeEmptyStatement = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("EmptyStatement")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeExpressionStatement = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ExpressionStatement")),
      (node$0.expression = null),
      (node$0.directive = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeIfStatement = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("IfStatement")),
      (node$0.test = null),
      (node$0.consequent = null),
      (node$0.alternate = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.test = deserializeExpression(pos + 16);
    node$0.consequent = deserializeStatement(pos + 32);
    node$0.alternate = deserializeOptionStatement(pos + 48);
    parent = previousParent;
    return node$0;
  },
  deserializeDoWhileStatement = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("DoWhileStatement")),
      (node$0.body = null),
      (node$0.test = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.body = deserializeStatement(pos + 16);
    node$0.test = deserializeExpression(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeWhileStatement = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("WhileStatement")),
      (node$0.test = null),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.test = deserializeExpression(pos + 16);
    node$0.body = deserializeStatement(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeForStatement = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ForStatement")),
      (node$0.init = null),
      (node$0.test = null),
      (node$0.update = null),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.init = deserializeOptionForStatementInit(pos + 16);
    node$0.test = deserializeOptionExpression(pos + 32);
    node$0.update = deserializeOptionExpression(pos + 48);
    node$0.body = deserializeStatement(pos + 64);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ForInStatement")),
      (node$0.left = null),
      (node$0.right = null),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.left = deserializeForStatementLeft(pos + 16);
    node$0.right = deserializeExpression(pos + 32);
    node$0.body = deserializeStatement(pos + 48);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ForOfStatement")),
      (node$0.await = uint8[pos + 64] === 1),
      (node$0.left = null),
      (node$0.right = null),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.left = deserializeForStatementLeft(pos + 16);
    node$0.right = deserializeExpression(pos + 32);
    node$0.body = deserializeStatement(pos + 48);
    parent = previousParent;
    return node$0;
  },
  deserializeContinueStatement = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ContinueStatement")),
      (node$0.label = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.label = deserializeOptionLabelIdentifier(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeBreakStatement = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("BreakStatement")),
      (node$0.label = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.label = deserializeOptionLabelIdentifier(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeReturnStatement = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ReturnStatement")),
      (node$0.argument = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.argument = deserializeOptionExpression(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeWithStatement = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("WithStatement")),
      (node$0.object = null),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.object = deserializeExpression(pos + 16);
    node$0.body = deserializeStatement(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeSwitchStatement = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("SwitchStatement")),
      (node$0.discriminant = null),
      (node$0.cases = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.discriminant = deserializeExpression(pos + 16);
    node$0.cases = deserializeVecSwitchCase(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeSwitchCase = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("SwitchCase")),
      (node$0.test = null),
      (node$0.consequent = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.test = deserializeOptionExpression(pos + 16);
    node$0.consequent = deserializeVecStatement(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeLabeledStatement = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("LabeledStatement")),
      (node$0.label = null),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.label = deserializeLabelIdentifier(pos + 16);
    node$0.body = deserializeStatement(pos + 48);
    parent = previousParent;
    return node$0;
  },
  deserializeThrowStatement = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ThrowStatement")),
      (node$0.argument = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeTryStatement = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TryStatement")),
      (node$0.block = null),
      (node$0.handler = null),
      (node$0.finalizer = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.block = deserializeBlockStatement(int32[(pos >> 2) + 4]);
    node$0.handler = deserializeOptionBoxCatchClause(pos + 24);
    node$0.finalizer = deserializeOptionBoxBlockStatement(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeCatchClause = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("CatchClause")),
      (node$0.param = null),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.param = deserializeOptionCatchParameter(pos + 16);
    node$0.body = deserializeBlockStatement(int32[(pos >> 2) + 14]);
    parent = previousParent;
    return node$0;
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
    let node$0, start;
    return (
      (node$0 = new AstNode("DebuggerStatement")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("AssignmentPattern")),
      (node$0.decorators = []),
      (node$0.left = null),
      (node$0.right = null),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.left = deserializeBindingPattern(pos + 16);
    node$0.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeObjectPattern = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ObjectPattern")),
      (node$0.decorators = []),
      (node$0.properties = null),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    start = deserializeVecBindingProperty(pos + 16);
    pos = deserializeOptionBoxBindingRestElement(pos + 40);
    pos !== null && start.push(pos);
    node$0.properties = start;
    parent = previousParent;
    return node$0;
  },
  deserializeBindingProperty = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("Property")),
      (node$0.kind = "init"),
      (node$0.key = null),
      (node$0.value = null),
      (node$0.method = false),
      (node$0.shorthand = uint8[pos + 12] === 1),
      (node$0.computed = uint8[pos + 16] < 64),
      (node$0.optional = false),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.key = deserializePropertyKey(pos + 16);
    node$0.value = deserializeBindingPattern(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeArrayPattern = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ArrayPattern")),
      (node$0.decorators = []),
      (node$0.elements = null),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    start = deserializeVecArrayPatternElement(pos + 16);
    pos = deserializeOptionBoxBindingRestElement(pos + 40);
    pos !== null && start.push(pos);
    node$0.elements = start;
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("RestElement")),
      (node$0.decorators = []),
      (node$0.argument = null),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.value = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.argument = deserializeBindingPattern(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeFunction = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode(deserializeFunctionType(pos + 88))),
      (node$0.id = null),
      (node$0.generator = uint8[pos + 89] === 1),
      (node$0.async = uint8[pos + 90] === 1),
      (node$0.declare = uint8[pos + 91] === 1),
      (node$0.typeParameters = null),
      (node$0.params = null),
      (node$0.returnType = null),
      (node$0.body = null),
      (node$0.expression = false),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    start = deserializeFormalParameters(int32[(pos >> 2) + 16]);
    end = deserializeOptionBoxTSThisParameter(pos + 56);
    end !== null && start.unshift(end);
    node$0.id = deserializeOptionBindingIdentifier(pos + 16);
    node$0.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 48);
    node$0.params = start;
    node$0.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 72);
    node$0.body = deserializeOptionBoxFunctionBody(pos + 80);
    parent = previousParent;
    return node$0;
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
    let node$0,
      params = deserializeVecFormalParameter(pos + 16);
    pos = int32[(pos >> 2) + 10];
    if (pos !== 0) {
      let start,
        end,
        previousParent = parent;
      node$0 = parent =
        ((node$0 = new AstNode("RestElement")),
        (node$0.decorators = []),
        (node$0.argument = null),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.value = null),
        (node$0.start = start = int32[(pos >> 2) + 10]),
        (node$0.end = end = int32[(pos >> 2) + 11]),
        (node$0.range = [start, end]),
        (node$0.parent = previousParent),
        node$0);
      node$0.argument = deserializeBindingPattern(pos + 56);
      node$0.decorators = deserializeVecDecorator(pos + 16);
      node$0.decorators.length !== 0 && (start = node$0.decorators[0].start);
      node$0.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 72);
      node$0.typeAnnotation !== null && (end = node$0.typeAnnotation.end);
      node$0.start = start;
      node$0.end = end;
      node$0.range = [start, end];
      params.push(node$0);
      parent = previousParent;
    }
    return params;
  },
  deserializeFormalParameter = (pos) => {
    let readonly,
      override,
      assignEnd,
      node$0,
      param,
      previousParent = parent,
      hasInitializer = int32[(pos >> 2) + 16] !== 0;
    param = deserializeOptionTSAccessibility(pos + 13);
    readonly = uint8[pos + 14] === 1;
    override = uint8[pos + 15] === 1;
    if (param === null && !readonly && !override) {
      readonly = uint8[pos + 12] === 1;
      if (hasInitializer) {
        param = parent =
          ((node$0 = new AstNode("AssignmentPattern")),
          (node$0.decorators = null),
          (node$0.left = null),
          (node$0.right = null),
          (node$0.optional = readonly),
          (node$0.typeAnnotation = null),
          (node$0.start = param = int32[pos >> 2]),
          (node$0.end = hasInitializer = int32[(pos >> 2) + 1]),
          (node$0.range = [param, hasInitializer]),
          (node$0.parent = previousParent),
          node$0);
        param.decorators = deserializeVecDecorator(pos + 16);
        param.left = deserializeBindingPattern(pos + 40);
        param.left.decorators = [];
        param.left.optional = false;
        parent = param.left;
        node$0 = deserializeOptionBoxTSTypeAnnotation(pos + 56);
        param.left.typeAnnotation = node$0;
        if (node$0 !== null) {
          param.left.end = node$0.end;
          param.left.range[1] = node$0.end;
        }
        parent = param;
        param.right = deserializeOptionBoxExpression(pos + 64);
      } else {
        param = deserializeBindingPattern(pos + 40);
        param.parent = previousParent;
        parent = param;
        param.decorators = deserializeVecDecorator(pos + 16);
        param.optional = readonly;
        node$0 = deserializeOptionBoxTSTypeAnnotation(pos + 56);
        param.typeAnnotation = node$0;
        if (node$0 !== null) {
          param.end = node$0.end;
          param.range[1] = node$0.end;
        } else if (readonly) {
          param.end = int32[(pos >> 2) + 1];
          param.range[1] = int32[(pos >> 2) + 1];
        }
        parent = previousParent;
      }
    } else {
      param = parent =
        ((node$0 = new AstNode("TSParameterProperty")),
        (node$0.accessibility = param),
        (node$0.decorators = null),
        (node$0.override = override),
        (node$0.parameter = null),
        (node$0.readonly = readonly),
        (node$0.static = false),
        (node$0.start = param = int32[pos >> 2]),
        (node$0.end = readonly = int32[(pos >> 2) + 1]),
        (node$0.range = [param, readonly]),
        (node$0.parent = previousParent),
        node$0);
      param.decorators = deserializeVecDecorator(pos + 16);
      if (hasInitializer) {
        hasInitializer = deserializeBindingPattern(pos + 40);
        readonly = deserializeOptionBoxExpression(pos + 64);
        node$0 = parent =
          ((node$0 = new AstNode("AssignmentPattern")),
          (node$0.decorators = []),
          (node$0.left = null),
          (node$0.right = null),
          (node$0.optional = false),
          (node$0.typeAnnotation = null),
          (node$0.start = override = hasInitializer.start),
          (node$0.end = assignEnd = readonly.end),
          (node$0.range = [override, assignEnd]),
          (node$0.parent = param),
          node$0);
        node$0.left = hasInitializer;
        hasInitializer.parent = node$0;
        hasInitializer.decorators = [];
        hasInitializer.optional = false;
        parent = hasInitializer;
        pos = deserializeOptionBoxTSTypeAnnotation(pos + 56);
        hasInitializer.typeAnnotation = pos;
        if (pos !== null) {
          hasInitializer.end = pos.end;
          hasInitializer.range[1] = pos.end;
        }
        parent = node$0;
        node$0.right = readonly;
        readonly !== null && (readonly.parent = node$0);
        param.parameter = node$0;
      } else {
        param.parameter = deserializeBindingPattern(pos + 40);
        param.parameter.decorators = [];
        node$0 = uint8[pos + 12] === 1;
        param.parameter.optional = node$0;
        parent = param.parameter;
        hasInitializer = deserializeOptionBoxTSTypeAnnotation(pos + 56);
        param.parameter.typeAnnotation = hasInitializer;
        if (hasInitializer !== null) {
          param.parameter.end = hasInitializer.end;
          param.parameter.range[1] = hasInitializer.end;
        } else if (node$0) {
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("BlockStatement")),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.body =
      int32[(pos >> 2) + 6] === 0
        ? deserializeVecStatement(pos + 40)
        : deserializeVecStatement(pos + 40, deserializeVecDirective(pos + 16));
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ArrowFunctionExpression")),
      (node$0.expression = uint8[pos + 40] !== 64),
      (node$0.async = uint8[pos + 56] === 1),
      (node$0.typeParameters = null),
      (node$0.params = null),
      (node$0.returnType = null),
      (node$0.body = null),
      (node$0.id = null),
      (node$0.generator = false),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    node$0.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
    node$0.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    node$0.body = deserializeArrowFunctionBody(pos + 40);
    parent = previousParent;
    return node$0;
  },
  deserializeYieldExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("YieldExpression")),
      (node$0.delegate = uint8[pos + 12] === 1),
      (node$0.argument = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.argument = deserializeOptionExpression(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeClass = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode(deserializeClassType(pos + 136))),
      (node$0.decorators = null),
      (node$0.id = null),
      (node$0.typeParameters = null),
      (node$0.superClass = null),
      (node$0.superTypeArguments = null),
      (node$0.implements = null),
      (node$0.body = null),
      (node$0.abstract = uint8[pos + 137] === 1),
      (node$0.declare = uint8[pos + 138] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    start = deserializeOptionExpression(pos + 80);
    node$0.decorators = deserializeVecDecorator(pos + 16);
    node$0.id = deserializeOptionBindingIdentifier(pos + 40);
    node$0.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 72);
    node$0.superClass = start;
    node$0.superTypeArguments =
      start === null
        ? null
        : deserializeOptionBoxTSTypeParameterInstantiation(pos + 80 + (pos + 16 - pos));
    node$0.implements = deserializeVecTSClassImplements(pos + 104);
    node$0.body = deserializeClassBody(int32[(pos >> 2) + 32]);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ClassBody")),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.body = deserializeVecClassElement(pos + 16);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode(deserializeMethodDefinitionType(pos + 12))),
      (node$0.decorators = null),
      (node$0.key = null),
      (node$0.value = null),
      (node$0.kind = deserializeMethodDefinitionKind(pos + 13)),
      (node$0.computed = uint8[pos + 40] < 64),
      (node$0.static = uint8[pos + 14] === 1),
      (node$0.override = uint8[pos + 15] === 1),
      (node$0.optional = uint8[pos + 64] === 1),
      (node$0.accessibility = deserializeOptionTSAccessibility(pos + 65)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.decorators = deserializeVecDecorator(pos + 16);
    node$0.key = deserializePropertyKey(pos + 40);
    node$0.value = deserializeFunction(int32[(pos >> 2) + 14]);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode(deserializePropertyDefinitionType(pos + 12))),
      (node$0.decorators = null),
      (node$0.key = null),
      (node$0.typeAnnotation = null),
      (node$0.value = null),
      (node$0.computed = uint8[pos + 40] < 64),
      (node$0.static = uint8[pos + 13] === 1),
      (node$0.declare = uint8[pos + 14] === 1),
      (node$0.override = uint8[pos + 15] === 1),
      (node$0.optional = uint8[pos + 80] === 1),
      (node$0.definite = uint8[pos + 81] === 1),
      (node$0.readonly = uint8[pos + 82] === 1),
      (node$0.accessibility = deserializeOptionTSAccessibility(pos + 83)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.decorators = deserializeVecDecorator(pos + 16);
    node$0.key = deserializePropertyKey(pos + 40);
    node$0.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
    node$0.value = deserializeOptionExpression(pos + 64);
    parent = previousParent;
    return node$0;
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
    let node$0, start;
    start = int32[(pos >> 2) + 4];
    let nameStrLen = int32[(pos >> 2) + 6];
    return (
      (node$0 = new AstNode("PrivateIdentifier")),
      (node$0.name =
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, nameStrLen)
          : deserializeStrSlow(start, nameStrLen)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeStaticBlock = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("StaticBlock")),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.body = deserializeVecStatement(pos + 16);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode(deserializeAccessorPropertyType(pos + 12))),
      (node$0.decorators = null),
      (node$0.key = null),
      (node$0.typeAnnotation = null),
      (node$0.value = null),
      (node$0.computed = uint8[pos + 40] < 64),
      (node$0.static = uint8[pos + 13] === 1),
      (node$0.override = uint8[pos + 14] === 1),
      (node$0.definite = uint8[pos + 15] === 1),
      (node$0.accessibility = deserializeOptionTSAccessibility(pos + 80)),
      (node$0.declare = false),
      (node$0.optional = false),
      (node$0.readonly = false),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.decorators = deserializeVecDecorator(pos + 16);
    node$0.key = deserializePropertyKey(pos + 40);
    node$0.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
    node$0.value = deserializeOptionExpression(pos + 64);
    parent = previousParent;
    return node$0;
  },
  deserializeImportExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ImportExpression")),
      (node$0.source = null),
      (node$0.options = null),
      (node$0.phase = deserializeOptionImportPhase(pos + 12)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.source = deserializeExpression(pos + 16);
    node$0.options = deserializeOptionExpression(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeImportDeclaration = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ImportDeclaration")),
      (node$0.specifiers = null),
      (node$0.source = null),
      (node$0.phase = deserializeOptionImportPhase(pos + 12)),
      (node$0.attributes = null),
      (node$0.importKind = deserializeImportOrExportKind(pos + 13)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    start = deserializeOptionVecImportDeclarationSpecifier(pos + 16);
    start === null && (start = []);
    end = deserializeOptionBoxWithClause(pos + 88);
    node$0.specifiers = start;
    node$0.source = deserializeStringLiteral(pos + 40);
    node$0.attributes = end === null ? [] : end.attributes;
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ImportSpecifier")),
      (node$0.imported = null),
      (node$0.local = null),
      (node$0.importKind = deserializeImportOrExportKind(pos + 12)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.imported = deserializeModuleExportName(pos + 16);
    node$0.local = deserializeBindingIdentifier(pos + 72);
    parent = previousParent;
    return node$0;
  },
  deserializeImportDefaultSpecifier = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ImportDefaultSpecifier")),
      (node$0.local = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.local = deserializeBindingIdentifier(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeImportNamespaceSpecifier = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ImportNamespaceSpecifier")),
      (node$0.local = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.local = deserializeBindingIdentifier(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeWithClause = (pos) => ({ attributes: deserializeVecImportAttribute(pos + 16) }),
  deserializeImportAttribute = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ImportAttribute")),
      (node$0.key = null),
      (node$0.value = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.key = deserializeImportAttributeKey(pos + 16);
    node$0.value = deserializeStringLiteral(pos + 72);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ExportNamedDeclaration")),
      (node$0.declaration = null),
      (node$0.specifiers = []),
      (node$0.source = null),
      (node$0.exportKind = null),
      (node$0.attributes = []),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    pos = deserializeDeclaration(pos + 16);
    node$0.declaration = pos;
    node$0.exportKind =
      pos.declare === true
      || pos.type === "TSTypeAliasDeclaration"
      || pos.type === "TSInterfaceDeclaration"
        ? "type"
        : "value";
    parent = previousParent;
    return node$0;
  },
  deserializeExportNamedDeclaration = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ExportNamedDeclaration")),
      (node$0.declaration = null),
      (node$0.specifiers = null),
      (node$0.source = null),
      (node$0.exportKind = deserializeImportOrExportKind(pos + 12)),
      (node$0.attributes = []),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.specifiers = deserializeVecExportSpecifier(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeExportFromDeclaration = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ExportNamedDeclaration")),
      (node$0.declaration = null),
      (node$0.specifiers = null),
      (node$0.source = null),
      (node$0.exportKind = deserializeImportOrExportKind(pos + 12)),
      (node$0.attributes = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    start = deserializeOptionBoxWithClause(pos + 88);
    node$0.specifiers = deserializeVecExportSpecifier(pos + 16);
    node$0.source = deserializeStringLiteral(pos + 40);
    node$0.attributes = start === null ? [] : start.attributes;
    parent = previousParent;
    return node$0;
  },
  deserializeExportDefaultDeclaration = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ExportDefaultDeclaration")),
      (node$0.declaration = null),
      (node$0.exportKind = "value"),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.declaration = deserializeExportDefaultDeclarationKind(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeExportAllDeclaration = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ExportAllDeclaration")),
      (node$0.exported = null),
      (node$0.source = null),
      (node$0.attributes = null),
      (node$0.exportKind = deserializeImportOrExportKind(pos + 12)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    start = deserializeOptionBoxWithClause(pos + 120);
    node$0.exported = deserializeOptionModuleExportName(pos + 16);
    node$0.source = deserializeStringLiteral(pos + 72);
    node$0.attributes = start === null ? [] : start.attributes;
    parent = previousParent;
    return node$0;
  },
  deserializeExportSpecifier = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("ExportSpecifier")),
      (node$0.local = null),
      (node$0.exported = null),
      (node$0.exportKind = deserializeImportOrExportKind(pos + 12)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.local = deserializeModuleExportName(pos + 16);
    node$0.exported = deserializeModuleExportName(pos + 72);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("V8IntrinsicExpression")),
      (node$0.name = null),
      (node$0.arguments = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.name = deserializeIdentifierName(pos + 16);
    node$0.arguments = deserializeVecArgument(pos + 48);
    parent = previousParent;
    return node$0;
  },
  deserializeBooleanLiteral = (pos) => {
    let value = uint8[pos + 12] === 1,
      start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      previousParent = parent;
    pos = parent =
      ((pos = new AstNode("Literal")),
      (pos.value = value),
      (pos.raw = null),
      (pos.start = start),
      (pos.end = end),
      (pos.range = [start, end]),
      (pos.parent = parent),
      pos);
    pos.raw = start === 0 && end === 0 ? null : value + "";
    parent = previousParent;
    return pos;
  },
  deserializeNullLiteral = (pos) => {
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1];
    return (
      (pos = new AstNode("Literal")),
      (pos.value = null),
      (pos.raw = start === 0 && end === 0 ? null : "null"),
      (pos.start = start),
      (pos.end = end),
      (pos.range = [start, end]),
      (pos.parent = parent),
      pos
    );
  },
  deserializeNumericLiteral = (pos) => {
    let node$0,
      start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1];
    return (
      (node$0 = new AstNode("Literal")),
      (node$0.value = float64[(pos >> 3) + 4]),
      (node$0.raw = int32[(pos >> 2) + 4] === 0 ? null : sourceText.slice(start, end)),
      (node$0.start = start),
      (node$0.end = end),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeStringLiteral = (pos) => {
    let node$0,
      start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      valueStrPos = int32[(pos >> 2) + 4],
      valueStrLen = int32[(pos >> 2) + 6];
    return (
      (node$0 = new AstNode("Literal")),
      (node$0.value =
        valueStrPos >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(valueStrPos - sourceStartPos, valueStrLen)
          : deserializeJSStrSlow(pos + 16, valueStrPos, valueStrLen)),
      (node$0.raw = int32[(pos >> 2) + 8] === 0 ? null : sourceText.slice(start, end)),
      (node$0.start = start),
      (node$0.end = end),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeBigIntLiteral = (pos) => {
    let node$0,
      start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      bigint = deserializeStr(pos + 16);
    return (
      (node$0 = new AstNode("Literal")),
      (node$0.value = BigInt(bigint)),
      (node$0.raw = int32[(pos >> 2) + 8] === 0 ? null : sourceText.slice(start, end)),
      (node$0.bigint = bigint),
      (node$0.start = start),
      (node$0.end = end),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeRegExpLiteral = (pos) => {
    let node$0,
      start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("Literal")),
      (node$0.value = null),
      (node$0.raw = int32[(pos >> 2) + 12] === 0 ? null : sourceText.slice(start, end)),
      (node$0.regex = null),
      (node$0.start = start),
      (node$0.end = end),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    pos = deserializeRegExp(pos + 16);
    start = null;
    try {
      start = new RegExp(pos.pattern, pos.flags);
    } catch {}
    node$0.value = start;
    node$0.regex = pos;
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("JSXElement")),
      (node$0.openingElement = null),
      (node$0.children = null),
      (node$0.closingElement = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    start = deserializeOptionBoxJSXClosingElement(pos + 48);
    end = deserializeJSXOpeningElement(int32[(pos >> 2) + 4]);
    start === null && (end.selfClosing = true);
    node$0.openingElement = end;
    node$0.children = deserializeVecJSXChild(pos + 24);
    node$0.closingElement = start;
    parent = previousParent;
    return node$0;
  },
  deserializeJSXOpeningElement = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("JSXOpeningElement")),
      (node$0.name = null),
      (node$0.typeArguments = null),
      (node$0.attributes = null),
      (node$0.selfClosing = false),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.name = deserializeJSXElementName(pos + 16);
    node$0.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    node$0.attributes = deserializeVecJSXAttributeItem(pos + 40);
    parent = previousParent;
    return node$0;
  },
  deserializeJSXClosingElement = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("JSXClosingElement")),
      (node$0.name = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.name = deserializeJSXElementName(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeJSXFragment = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("JSXFragment")),
      (node$0.openingFragment = null),
      (node$0.children = null),
      (node$0.closingFragment = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.openingFragment = deserializeJSXOpeningFragment(pos + 16);
    node$0.children = deserializeVecJSXChild(pos + 32);
    node$0.closingFragment = deserializeJSXClosingFragment(pos + 56);
    parent = previousParent;
    return node$0;
  },
  deserializeJSXOpeningFragment = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("JSXOpeningFragment")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeJSXClosingFragment = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("JSXClosingFragment")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeJSXElementName = (pos) => {
    let ident;
    switch (uint8[pos]) {
      case 0:
        return deserializeJSXIdentifier(int32[(pos >> 2) + 2]);
      case 1:
        ident = deserializeIdentifierReference(int32[(pos >> 2) + 2]);
        return (
          (pos = new AstNode("JSXIdentifier")),
          (pos.name = ident.name),
          (pos.start = ident.start),
          (pos.end = ident.end),
          (pos.range = ident.range),
          (pos.parent = parent),
          pos
        );
      case 2:
        return deserializeJSXNamespacedName(int32[(pos >> 2) + 2]);
      case 3:
        return deserializeJSXMemberExpression(int32[(pos >> 2) + 2]);
      case 4:
        ident = deserializeThisExpression(int32[(pos >> 2) + 2]);
        return (
          (pos = new AstNode("JSXIdentifier")),
          (pos.name = "this"),
          (pos.start = ident.start),
          (pos.end = ident.end),
          (pos.range = ident.range),
          (pos.parent = parent),
          pos
        );
      default:
        return null;
    }
  },
  deserializeJSXNamespacedName = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("JSXNamespacedName")),
      (node$0.namespace = null),
      (node$0.name = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.namespace = deserializeJSXIdentifier(pos + 16);
    node$0.name = deserializeJSXIdentifier(pos + 48);
    parent = previousParent;
    return node$0;
  },
  deserializeJSXMemberExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("JSXMemberExpression")),
      (node$0.object = null),
      (node$0.property = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.object = deserializeJSXMemberExpressionObject(pos + 16);
    node$0.property = deserializeJSXIdentifier(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeJSXMemberExpressionObject = (pos) => {
    let ident;
    switch (uint8[pos]) {
      case 0:
        ident = deserializeIdentifierReference(int32[(pos >> 2) + 2]);
        return (
          (pos = new AstNode("JSXIdentifier")),
          (pos.name = ident.name),
          (pos.start = ident.start),
          (pos.end = ident.end),
          (pos.range = ident.range),
          (pos.parent = parent),
          pos
        );
      case 1:
        return deserializeJSXMemberExpression(int32[(pos >> 2) + 2]);
      case 2:
        ident = deserializeThisExpression(int32[(pos >> 2) + 2]);
        return (
          (pos = new AstNode("JSXIdentifier")),
          (pos.name = "this"),
          (pos.start = ident.start),
          (pos.end = ident.end),
          (pos.range = ident.range),
          (pos.parent = parent),
          pos
        );
      default:
        return null;
    }
  },
  deserializeJSXExpressionContainer = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("JSXExpressionContainer")),
      (node$0.expression = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.expression = deserializeJSXExpression(pos + 16);
    parent = previousParent;
    return node$0;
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
    let node$0, start;
    return (
      (node$0 = new AstNode("JSXEmptyExpression")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("JSXAttribute")),
      (node$0.name = null),
      (node$0.value = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.name = deserializeJSXAttributeName(pos + 16);
    node$0.value = deserializeOptionJSXAttributeValue(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeJSXSpreadAttribute = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("JSXSpreadAttribute")),
      (node$0.argument = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return node$0;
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
    let node$0, start;
    start = int32[(pos >> 2) + 4];
    let nameStrLen = int32[(pos >> 2) + 6];
    return (
      (node$0 = new AstNode("JSXIdentifier")),
      (node$0.name =
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, nameStrLen)
          : deserializeStrSlow(start, nameStrLen)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("JSXSpreadChild")),
      (node$0.expression = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeJSXText = (pos) => {
    let node$0,
      start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      valueStrPos = int32[(pos >> 2) + 4],
      valueStrLen = int32[(pos >> 2) + 6];
    return (
      (node$0 = new AstNode("JSXText")),
      (node$0.value =
        valueStrPos >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(valueStrPos - sourceStartPos, valueStrLen)
          : deserializeStrSlow(valueStrPos, valueStrLen)),
      (node$0.raw = int32[(pos >> 2) + 8] === 0 ? null : sourceText.slice(start, end)),
      (node$0.start = start),
      (node$0.end = end),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSThisParameter = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("Identifier")),
      (node$0.decorators = []),
      (node$0.name = "this"),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 24);
    parent = previousParent;
    return node$0;
  },
  deserializeTSEnumDeclaration = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSEnumDeclaration")),
      (node$0.id = null),
      (node$0.body = null),
      (node$0.const = uint8[pos + 12] === 1),
      (node$0.declare = uint8[pos + 13] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.id = deserializeBindingIdentifier(pos + 16);
    node$0.body = deserializeTSEnumBody(pos + 48);
    parent = previousParent;
    return node$0;
  },
  deserializeTSEnumBody = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSEnumBody")),
      (node$0.members = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.members = deserializeVecTSEnumMember(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeTSEnumMember = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSEnumMember")),
      (node$0.id = null),
      (node$0.initializer = null),
      (node$0.computed = uint8[pos + 16] > 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.id = deserializeTSEnumMemberName(pos + 16);
    node$0.initializer = deserializeOptionExpression(pos + 32);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSTypeAnnotation")),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeTSLiteralType = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSLiteralType")),
      (node$0.literal = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.literal = deserializeTSLiteral(pos + 16);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSConditionalType")),
      (node$0.checkType = null),
      (node$0.extendsType = null),
      (node$0.trueType = null),
      (node$0.falseType = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.checkType = deserializeTSType(pos + 16);
    node$0.extendsType = deserializeTSType(pos + 32);
    node$0.trueType = deserializeTSType(pos + 48);
    node$0.falseType = deserializeTSType(pos + 64);
    parent = previousParent;
    return node$0;
  },
  deserializeTSUnionType = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSUnionType")),
      (node$0.types = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.types = deserializeVecTSType(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeTSIntersectionType = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSIntersectionType")),
      (node$0.types = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.types = deserializeVecTSType(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeTSParenthesizedType = (pos) => {
    pos = deserializeTSType(pos + 16);
    return pos;
  },
  deserializeTSTypeOperator = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSTypeOperator")),
      (node$0.operator = deserializeTSTypeOperatorOperator(pos + 12)),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSArrayType")),
      (node$0.elementType = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.elementType = deserializeTSType(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeTSIndexedAccessType = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSIndexedAccessType")),
      (node$0.objectType = null),
      (node$0.indexType = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.objectType = deserializeTSType(pos + 16);
    node$0.indexType = deserializeTSType(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeTSTupleType = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSTupleType")),
      (node$0.elementTypes = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.elementTypes = deserializeVecTSTupleElement(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeTSNamedTupleMember = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSNamedTupleMember")),
      (node$0.label = null),
      (node$0.elementType = null),
      (node$0.optional = uint8[pos + 12] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.label = deserializeIdentifierName(pos + 16);
    node$0.elementType = deserializeTSTupleElement(pos + 48);
    parent = previousParent;
    return node$0;
  },
  deserializeTSOptionalType = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSOptionalType")),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeTSRestType = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSRestType")),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return node$0;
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
    let node$0, start;
    return (
      (node$0 = new AstNode("TSAnyKeyword")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSStringKeyword = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("TSStringKeyword")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSBooleanKeyword = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("TSBooleanKeyword")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSNumberKeyword = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("TSNumberKeyword")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSNeverKeyword = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("TSNeverKeyword")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSIntrinsicKeyword = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("TSIntrinsicKeyword")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSUnknownKeyword = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("TSUnknownKeyword")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSNullKeyword = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("TSNullKeyword")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSUndefinedKeyword = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("TSUndefinedKeyword")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSVoidKeyword = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("TSVoidKeyword")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSSymbolKeyword = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("TSSymbolKeyword")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSThisType = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("TSThisType")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSObjectKeyword = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("TSObjectKeyword")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSBigIntKeyword = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("TSBigIntKeyword")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
  },
  deserializeTSTypeReference = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSTypeReference")),
      (node$0.typeName = null),
      (node$0.typeArguments = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.typeName = deserializeTSTypeName(pos + 16);
    node$0.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSQualifiedName")),
      (node$0.left = null),
      (node$0.right = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.left = deserializeTSTypeName(pos + 16);
    node$0.right = deserializeIdentifierName(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeTSTypeParameterInstantiation = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSTypeParameterInstantiation")),
      (node$0.params = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.params = deserializeVecTSType(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeTSTypeParameter = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSTypeParameter")),
      (node$0.name = null),
      (node$0.constraint = null),
      (node$0.default = null),
      (node$0.in = uint8[pos + 12] === 1),
      (node$0.out = uint8[pos + 13] === 1),
      (node$0.const = uint8[pos + 14] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.name = deserializeBindingIdentifier(pos + 16);
    node$0.constraint = deserializeOptionTSType(pos + 48);
    node$0.default = deserializeOptionTSType(pos + 64);
    parent = previousParent;
    return node$0;
  },
  deserializeTSTypeParameterDeclaration = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSTypeParameterDeclaration")),
      (node$0.params = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.params = deserializeVecTSTypeParameter(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeTSTypeAliasDeclaration = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSTypeAliasDeclaration")),
      (node$0.id = null),
      (node$0.typeParameters = null),
      (node$0.typeAnnotation = null),
      (node$0.declare = uint8[pos + 72] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.id = deserializeBindingIdentifier(pos + 16);
    node$0.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 48);
    node$0.typeAnnotation = deserializeTSType(pos + 56);
    parent = previousParent;
    return node$0;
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
    let node$0,
      _0,
      _1,
      previousParent = parent;
    _0 = parent =
      ((node$0 = new AstNode("TSClassImplements")),
      (node$0.expression = null),
      (node$0.typeArguments = null),
      (node$0.start = _0 = int32[pos >> 2]),
      (node$0.end = _1 = int32[(pos >> 2) + 1]),
      (node$0.range = [_0, _1]),
      (node$0.parent = parent),
      node$0);
    _1 = deserializeTSTypeName(pos + 16);
    if (_1.type === "TSQualifiedName") {
      let object = _1.left,
        { right } = _1,
        start,
        end,
        previous = (_1 =
          ((node$0 = new AstNode("MemberExpression")),
          (node$0.object = object),
          (node$0.property = right),
          (node$0.optional = false),
          (node$0.computed = false),
          (node$0.start = start = _1.start),
          (node$0.end = end = _1.end),
          (node$0.range = [start, end]),
          (node$0.parent = parent),
          node$0));
      right.parent = previous;
      for (;;) {
        if (object.type !== "TSQualifiedName") {
          object.parent = previous;
          break;
        }
        let { left, right } = object;
        previous = previous.object =
          ((node$0 = new AstNode("MemberExpression")),
          (node$0.object = left),
          (node$0.property = right),
          (node$0.optional = false),
          (node$0.computed = false),
          (node$0.start = start = object.start),
          (node$0.end = end = object.end),
          (node$0.range = [start, end]),
          (node$0.parent = previous),
          node$0);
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSInterfaceDeclaration")),
      (node$0.id = null),
      (node$0.typeParameters = null),
      (node$0.extends = null),
      (node$0.body = null),
      (node$0.declare = uint8[pos + 88] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.id = deserializeBindingIdentifier(pos + 16);
    node$0.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 48);
    node$0.extends = deserializeVecTSInterfaceHeritage(pos + 56);
    node$0.body = deserializeTSInterfaceBody(int32[(pos >> 2) + 20]);
    parent = previousParent;
    return node$0;
  },
  deserializeTSInterfaceBody = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSInterfaceBody")),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.body = deserializeVecTSSignature(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeTSPropertySignature = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSPropertySignature")),
      (node$0.computed = uint8[pos + 16] < 64),
      (node$0.optional = uint8[pos + 12] === 1),
      (node$0.readonly = uint8[pos + 13] === 1),
      (node$0.key = null),
      (node$0.typeAnnotation = null),
      (node$0.accessibility = null),
      (node$0.static = false),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.key = deserializePropertyKey(pos + 16);
    node$0.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSIndexSignature")),
      (node$0.parameters = null),
      (node$0.typeAnnotation = null),
      (node$0.readonly = uint8[pos + 12] === 1),
      (node$0.static = uint8[pos + 13] === 1),
      (node$0.accessibility = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.parameters = [deserializeTSIndexSignatureName(pos + 16)];
    node$0.typeAnnotation = deserializeTSTypeAnnotation(int32[(pos >> 2) + 14]);
    parent = previousParent;
    return node$0;
  },
  deserializeTSCallSignatureDeclaration = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSCallSignatureDeclaration")),
      (node$0.typeParameters = null),
      (node$0.params = null),
      (node$0.returnType = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    start = deserializeFormalParameters(int32[(pos >> 2) + 8]);
    end = deserializeOptionBoxTSThisParameter(pos + 24);
    end !== null && start.unshift(end);
    node$0.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    node$0.params = start;
    node$0.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 40);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSMethodSignature")),
      (node$0.key = null),
      (node$0.computed = uint8[pos + 16] < 64),
      (node$0.optional = uint8[pos + 64] === 1),
      (node$0.kind = deserializeTSMethodSignatureKind(pos + 65)),
      (node$0.typeParameters = null),
      (node$0.params = null),
      (node$0.returnType = null),
      (node$0.accessibility = null),
      (node$0.readonly = false),
      (node$0.static = false),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    start = deserializeFormalParameters(int32[(pos >> 2) + 12]);
    end = deserializeOptionBoxTSThisParameter(pos + 40);
    end !== null && start.unshift(end);
    node$0.key = deserializePropertyKey(pos + 16);
    node$0.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 32);
    node$0.params = start;
    node$0.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 56);
    parent = previousParent;
    return node$0;
  },
  deserializeTSConstructSignatureDeclaration = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSConstructSignatureDeclaration")),
      (node$0.typeParameters = null),
      (node$0.params = null),
      (node$0.returnType = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    node$0.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
    node$0.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeTSIndexSignatureName = (pos) => {
    let node$0, start, end;
    start = int32[(pos >> 2) + 4];
    end = int32[(pos >> 2) + 6];
    let previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("Identifier")),
      (node$0.decorators = []),
      (node$0.name =
        start >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(start - sourceStartPos, end)
          : deserializeStrSlow(start, end)),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.typeAnnotation = deserializeTSTypeAnnotation(int32[(pos >> 2) + 8]);
    parent = previousParent;
    return node$0;
  },
  deserializeTSInterfaceHeritage = (pos) => {
    let node$0,
      _2,
      _3,
      previousParent = parent;
    _2 = parent =
      ((node$0 = new AstNode("TSInterfaceHeritage")),
      (node$0.expression = null),
      (node$0.typeArguments = null),
      (node$0.start = _2 = int32[pos >> 2]),
      (node$0.end = _3 = int32[(pos >> 2) + 1]),
      (node$0.range = [_2, _3]),
      (node$0.parent = parent),
      node$0);
    _3 = deserializeTSTypeName(pos + 16);
    if (_3.type === "TSQualifiedName") {
      let object = _3.left,
        { right } = _3,
        start,
        end,
        previous = (_3 =
          ((node$0 = new AstNode("MemberExpression")),
          (node$0.object = object),
          (node$0.property = right),
          (node$0.optional = false),
          (node$0.computed = false),
          (node$0.start = start = _3.start),
          (node$0.end = end = _3.end),
          (node$0.range = [start, end]),
          (node$0.parent = parent),
          node$0));
      right.parent = previous;
      for (;;) {
        if (object.type !== "TSQualifiedName") {
          object.parent = previous;
          break;
        }
        let { left, right } = object;
        previous = previous.object =
          ((node$0 = new AstNode("MemberExpression")),
          (node$0.object = left),
          (node$0.property = right),
          (node$0.optional = false),
          (node$0.computed = false),
          (node$0.start = start = object.start),
          (node$0.end = end = object.end),
          (node$0.range = [start, end]),
          (node$0.parent = previous),
          node$0);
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSTypePredicate")),
      (node$0.parameterName = null),
      (node$0.asserts = uint8[pos + 12] === 1),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.parameterName = deserializeTSTypePredicateName(pos + 16);
    node$0.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      declare = uint8[pos + 80] === 1,
      previousParent = parent,
      withClause = deserializeOptionBoxWithClause(pos + 64),
      body = deserializeOptionBoxTSModuleBlock(pos + 72);
    node$0 = parent =
      ((node$0 = new AstNode("TSModuleDeclaration")),
      (node$0.id = null),
      withClause !== null && (node$0.attributes = withClause.attributes),
      body !== null && (node$0.body = body),
      (node$0.kind = "module"),
      (node$0.declare = declare),
      (node$0.global = false),
      (node$0.start = start),
      (node$0.end = end),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.id = deserializeStringLiteral(pos + 16);
    if (withClause !== null) for (let attribute of withClause.attributes) attribute.parent = node$0;
    body !== null && (body.parent = node$0);
    parent = previousParent;
    return node$0;
  },
  deserializeTSNamespaceDeclaration = (pos) => {
    let node$0,
      kind = deserializeTSNamespaceDeclarationKind(pos + 64),
      _4 = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      declare = uint8[pos + 65] === 1,
      previousParent = parent,
      body = deserializeTSNamespaceDeclarationBody(pos + 48);
    kind = parent =
      ((node$0 = new AstNode("TSModuleDeclaration")),
      (node$0.id = null),
      (node$0.body = body),
      (node$0.kind = kind),
      (node$0.declare = declare),
      (node$0.global = false),
      (node$0.start = _4),
      (node$0.end = end),
      (node$0.range = [_4, end]),
      (node$0.parent = parent),
      node$0);
    pos = deserializeBindingIdentifier(pos + 16);
    if (body.type === "TSModuleBlock") {
      kind.id = pos;
      body.parent = kind;
    } else {
      _4 = body.id;
      if (_4.type === "Identifier") {
        node$0 =
          kind.id =
          parent =
            ((node$0 = new AstNode("TSQualifiedName")),
            (node$0.left = pos),
            (node$0.right = _4),
            (node$0.start = end = pos.start),
            (node$0.end = declare = _4.end),
            (node$0.range = [end, declare]),
            (node$0.parent = kind),
            node$0);
        pos.parent = _4.parent = node$0;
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
            ((node$0 = new AstNode("TSQualifiedName")),
            (node$0.left = pos),
            (node$0.right = end),
            (node$0.start = start),
            (node$0.end = pos = end.end),
            (node$0.range = [start, pos]),
            (node$0.parent = _4),
            node$0);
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
    let node$0,
      start,
      end,
      previousParent = parent,
      keywordEnd;
    start = parent =
      ((node$0 = new AstNode("TSModuleDeclaration")),
      (node$0.id = null),
      (node$0.body = null),
      (node$0.kind = "global"),
      (node$0.declare = uint8[pos + 88] === 1),
      (node$0.global = true),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    start.id =
      ((node$0 = new AstNode("Identifier")),
      (node$0.decorators = []),
      (node$0.name = "global"),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = end = int32[(pos >> 2) + 4]),
      (node$0.end = keywordEnd = int32[(pos >> 2) + 5]),
      (node$0.range = [end, keywordEnd]),
      (node$0.parent = parent),
      node$0);
    start.body = deserializeTSModuleBlock(pos + 24);
    parent = previousParent;
    return start;
  },
  deserializeTSModuleBlock = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSModuleBlock")),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.body =
      int32[(pos >> 2) + 6] === 0
        ? deserializeVecStatement(pos + 40)
        : deserializeVecStatement(pos + 40, deserializeVecDirective(pos + 16));
    parent = previousParent;
    return node$0;
  },
  deserializeTSTypeLiteral = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSTypeLiteral")),
      (node$0.members = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.members = deserializeVecTSSignature(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeTSInferType = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSInferType")),
      (node$0.typeParameter = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.typeParameter = deserializeTSTypeParameter(int32[(pos >> 2) + 4]);
    parent = previousParent;
    return node$0;
  },
  deserializeTSTypeQuery = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSTypeQuery")),
      (node$0.exprName = null),
      (node$0.typeArguments = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.exprName = deserializeTSTypeQueryExprName(pos + 16);
    node$0.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSImportType")),
      (node$0.source = null),
      (node$0.options = null),
      (node$0.qualifier = null),
      (node$0.typeArguments = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.source = deserializeStringLiteral(pos + 16);
    node$0.options = deserializeOptionBoxObjectExpression(pos + 64);
    node$0.qualifier = deserializeOptionTSImportTypeQualifier(pos + 72);
    node$0.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 88);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSQualifiedName")),
      (node$0.left = null),
      (node$0.right = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.left = deserializeTSImportTypeQualifier(pos + 16);
    node$0.right = deserializeIdentifierName(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeTSFunctionType = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSFunctionType")),
      (node$0.typeParameters = null),
      (node$0.params = null),
      (node$0.returnType = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    start = deserializeFormalParameters(int32[(pos >> 2) + 8]);
    end = deserializeOptionBoxTSThisParameter(pos + 24);
    end !== null && start.unshift(end);
    node$0.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    node$0.params = start;
    node$0.returnType = deserializeTSTypeAnnotation(int32[(pos >> 2) + 10]);
    parent = previousParent;
    return node$0;
  },
  deserializeTSConstructorType = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSConstructorType")),
      (node$0.abstract = uint8[pos + 40] === 1),
      (node$0.typeParameters = null),
      (node$0.params = null),
      (node$0.returnType = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    node$0.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
    node$0.returnType = deserializeTSTypeAnnotation(int32[(pos >> 2) + 8]);
    parent = previousParent;
    return node$0;
  },
  deserializeTSMappedType = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSMappedType")),
      (node$0.key = null),
      (node$0.constraint = null),
      (node$0.nameType = null),
      (node$0.typeAnnotation = null),
      (node$0.optional = null),
      (node$0.readonly = deserializeOptionTSMappedTypeModifierOperator(pos + 97)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    start = deserializeOptionTSMappedTypeModifierOperator(pos + 96);
    start === null && (start = false);
    node$0.key = deserializeBindingIdentifier(pos + 16);
    node$0.constraint = deserializeTSType(pos + 48);
    node$0.nameType = deserializeOptionTSType(pos + 64);
    node$0.typeAnnotation = deserializeOptionTSType(pos + 80);
    node$0.optional = start;
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSTemplateLiteralType")),
      (node$0.quasis = null),
      (node$0.types = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.quasis = deserializeVecTemplateElement(pos + 16);
    node$0.types = deserializeVecTSType(pos + 40);
    parent = previousParent;
    return node$0;
  },
  deserializeTSAsExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSAsExpression")),
      (node$0.expression = null),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.expression = deserializeExpression(pos + 16);
    node$0.typeAnnotation = deserializeTSType(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeTSSatisfiesExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSSatisfiesExpression")),
      (node$0.expression = null),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.expression = deserializeExpression(pos + 16);
    node$0.typeAnnotation = deserializeTSType(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeTSTypeAssertion = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSTypeAssertion")),
      (node$0.typeAnnotation = null),
      (node$0.expression = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.typeAnnotation = deserializeTSType(pos + 16);
    node$0.expression = deserializeExpression(pos + 32);
    parent = previousParent;
    return node$0;
  },
  deserializeTSImportEqualsDeclaration = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSImportEqualsDeclaration")),
      (node$0.id = null),
      (node$0.moduleReference = null),
      (node$0.importKind = deserializeImportOrExportKind(pos + 12)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.id = deserializeBindingIdentifier(pos + 16);
    node$0.moduleReference = deserializeTSModuleReference(pos + 48);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSExternalModuleReference")),
      (node$0.expression = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.expression = deserializeStringLiteral(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeTSNonNullExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSNonNullExpression")),
      (node$0.expression = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeDecorator = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("Decorator")),
      (node$0.expression = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeTSExportAssignment = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSExportAssignment")),
      (node$0.expression = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeTSNamespaceExportDeclaration = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSNamespaceExportDeclaration")),
      (node$0.id = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.id = deserializeIdentifierName(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeTSInstantiationExpression = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSInstantiationExpression")),
      (node$0.expression = null),
      (node$0.typeArguments = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.expression = deserializeExpression(pos + 16);
    node$0.typeArguments = deserializeTSTypeParameterInstantiation(int32[(pos >> 2) + 8]);
    parent = previousParent;
    return node$0;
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
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSJSDocNullableType")),
      (node$0.typeAnnotation = null),
      (node$0.postfix = uint8[pos + 12] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeJSDocNonNullableType = (pos) => {
    let node$0,
      start,
      end,
      previousParent = parent;
    node$0 = parent =
      ((node$0 = new AstNode("TSJSDocNonNullableType")),
      (node$0.typeAnnotation = null),
      (node$0.postfix = uint8[pos + 12] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    node$0.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return node$0;
  },
  deserializeJSDocUnknownType = (pos) => {
    let node$0, start;
    return (
      (node$0 = new AstNode("TSJSDocUnknownType")),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = pos = int32[(pos >> 2) + 1]),
      (node$0.range = [start, pos]),
      (node$0.parent = parent),
      node$0
    );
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
    uint8[pos] === 255 ? null : deserializeTSMappedTypeModifierOperator(pos);
