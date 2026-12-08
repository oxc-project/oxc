// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/raw_transfer.rs`.

import { tokens, initTokens } from "../plugins/tokens.js";
import { comments, initComments } from "../plugins/comments.js";
import { getNodeLoc } from "../plugins/location.js";

let uint8,
  int32,
  float64,
  sourceText,
  sourceTextLatin,
  sourceStartPos = 0,
  firstNonAsciiPos = 0,
  parent = null;

const { fromCharCode } = String,
  { utf8Slice, latin1Slice } = Buffer.prototype,
  stringDecodeArrays = Array(65).fill(null);
for (let i = 0; i <= 64; i++) stringDecodeArrays[i] = Array(i).fill(0);

const NodeProto = Object.create(Object.prototype, {
  loc: {
    // Note: Not configurable
    get() {
      return getNodeLoc(this);
    },
    enumerable: true,
  },
});

export function deserializeProgramOnly(buffer, sourceText, sourceStartPos, sourceByteLen) {
  return deserializeWith(buffer, sourceText, sourceStartPos, sourceByteLen, deserializeProgram);
}

function deserializeWith(buffer, sourceTextInput, sourceStartPosInput, sourceByteLen, deserialize) {
  uint8 = buffer;
  int32 = buffer.int32;
  float64 = buffer.float64;
  sourceText = sourceTextInput;
  sourceStartPos = sourceStartPosInput;
  // Find first non-ASCII byte in source region.
  // `sourceText.substr()` can be used for strings which are within source text and ending before
  // this position, since byte offsets equal char offsets in the all-ASCII prefix.
  // Also decode source text as Latin-1 (or reuse `sourceText` if it's all ASCII).
  if (sourceText.length === sourceByteLen) {
    firstNonAsciiPos = sourceStartPos + sourceByteLen;
    sourceTextLatin = sourceText;
  } else {
    let i = sourceStartPos,
      sourceEndPos = sourceStartPos + sourceByteLen;
    for (; i < sourceEndPos && uint8[i] < 128; i++);
    firstNonAsciiPos = i;
    sourceTextLatin = latin1Slice.call(uint8, sourceStartPos, sourceEndPos);
  }
  let data = deserialize(int32[536870892]);
  resetBuffer();
  return data;
}

export function resetBuffer() {
  // Clear buffer and source text strings to allow them to be garbage collected
  uint8 = int32 = float64 = sourceText = sourceTextLatin = void 0;
}

function deserializeProgram(pos) {
  let node$0,
    start = int32[pos >> 2],
    end = int32[(pos >> 2) + 1],
    program = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "Program"),
      (node$0.body = null),
      (node$0.sourceType = deserializeModuleKind(pos + 137)),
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
      node$0)),
    body = deserializeVecDirective(pos + 88);
  program.body = deserializeVecStatement(pos + 112, body);
  parent = null;
  return program;
}

function deserializeExpression(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeBooleanLiteral(pos);
    case 1:
      return deserializeNullLiteral(pos);
    case 2:
      return deserializeNumericLiteral(pos);
    case 3:
      return deserializeBigIntLiteral(pos);
    case 4:
      return deserializeRegExpLiteral(pos);
    case 5:
      return deserializeStringLiteral(pos);
    case 6:
      return deserializeTemplateLiteral(pos);
    case 7:
      return deserializeIdentifierReference(pos);
    case 8:
      return deserializeSuper(pos);
    case 9:
      return deserializeArrayExpression(pos);
    case 10:
      return deserializeArrowFunctionExpression(pos);
    case 11:
      return deserializeAssignmentExpression(pos);
    case 12:
      return deserializeAwaitExpression(pos);
    case 13:
      return deserializeBinaryExpression(pos);
    case 14:
      return deserializeCallExpression(pos);
    case 15:
      return deserializeChainExpression(pos);
    case 16:
      return deserializeClass(pos);
    case 17:
      return deserializeConditionalExpression(pos);
    case 18:
      return deserializeFunction(pos);
    case 19:
      return deserializeImportExpression(pos);
    case 20:
      return deserializeLogicalExpression(pos);
    case 21:
      return deserializeNewExpression(pos);
    case 22:
      return deserializeObjectExpression(pos);
    case 23:
      return deserializeParenthesizedExpression(pos);
    case 24:
      return deserializeSequenceExpression(pos);
    case 25:
      return deserializeTaggedTemplateExpression(pos);
    case 26:
      return deserializeThisExpression(pos);
    case 27:
      return deserializeUnaryExpression(pos);
    case 28:
      return deserializeUpdateExpression(pos);
    case 29:
      return deserializeYieldExpression(pos);
    case 30:
      return deserializePrivateInExpression(pos);
    case 31:
      return deserializeImportMeta(pos);
    case 32:
      return deserializeNewTarget(pos);
    case 33:
      return deserializeJSXElement(pos);
    case 34:
      return deserializeJSXFragment(pos);
    case 35:
      return deserializeTSAsExpression(pos);
    case 36:
      return deserializeTSSatisfiesExpression(pos);
    case 37:
      return deserializeTSTypeAssertion(pos);
    case 38:
      return deserializeTSNonNullExpression(pos);
    case 39:
      return deserializeTSInstantiationExpression(pos);
    case 40:
      return deserializeV8IntrinsicExpression(pos);
    case 48:
      return deserializeComputedMemberExpression(pos);
    case 49:
      return deserializeStaticMemberExpression(pos);
    case 50:
      return deserializePrivateFieldExpression(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for Expression`);
  }
}

function deserializeIdentifierName(pos) {
  let node$0,
    start = int32[pos >> 2],
    end = int32[(pos >> 2) + 1];
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "Identifier"),
    (node$0.decorators = []),
    (node$0.name =
      int32[(pos >> 2) + 4] >= sourceStartPos
        ? sourceText.slice(start, end)
        : deserializeStr(pos + 16)),
    (node$0.optional = false),
    (node$0.typeAnnotation = null),
    (node$0.start = start),
    (node$0.end = end),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeIdentifierReference(pos) {
  let node$0,
    start = int32[pos >> 2],
    end = int32[(pos >> 2) + 1];
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "Identifier"),
    (node$0.decorators = []),
    (node$0.name =
      int32[(pos >> 2) + 4] >= sourceStartPos
        ? sourceText.slice(start, end)
        : deserializeStr(pos + 16)),
    (node$0.optional = false),
    (node$0.typeAnnotation = null),
    (node$0.start = start),
    (node$0.end = end),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeBindingIdentifier(pos) {
  let node$0,
    start = int32[pos >> 2],
    end = int32[(pos >> 2) + 1];
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "Identifier"),
    (node$0.decorators = []),
    (node$0.name =
      int32[(pos >> 2) + 4] >= sourceStartPos
      && sourceText.charCodeAt(start) !== 34
      && sourceText.charCodeAt(start) !== 39
        ? sourceText.slice(start, end)
        : deserializeStr(pos + 16)),
    (node$0.optional = false),
    (node$0.typeAnnotation = null),
    (node$0.start = start),
    (node$0.end = end),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeLabelIdentifier(pos) {
  let node$0,
    start = int32[pos >> 2],
    end = int32[(pos >> 2) + 1];
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "Identifier"),
    (node$0.decorators = []),
    (node$0.name =
      int32[(pos >> 2) + 4] >= sourceStartPos
        ? sourceText.slice(start, end)
        : deserializeStr(pos + 16)),
    (node$0.optional = false),
    (node$0.typeAnnotation = null),
    (node$0.start = start),
    (node$0.end = end),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeThisExpression(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "ThisExpression"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeArrayExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ArrayExpression"),
      (node$0.elements = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.elements = deserializeVecArrayExpressionElement(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeArrayExpressionElement(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeBooleanLiteral(pos);
    case 1:
      return deserializeNullLiteral(pos);
    case 2:
      return deserializeNumericLiteral(pos);
    case 3:
      return deserializeBigIntLiteral(pos);
    case 4:
      return deserializeRegExpLiteral(pos);
    case 5:
      return deserializeStringLiteral(pos);
    case 6:
      return deserializeTemplateLiteral(pos);
    case 7:
      return deserializeIdentifierReference(pos);
    case 8:
      return deserializeSuper(pos);
    case 9:
      return deserializeArrayExpression(pos);
    case 10:
      return deserializeArrowFunctionExpression(pos);
    case 11:
      return deserializeAssignmentExpression(pos);
    case 12:
      return deserializeAwaitExpression(pos);
    case 13:
      return deserializeBinaryExpression(pos);
    case 14:
      return deserializeCallExpression(pos);
    case 15:
      return deserializeChainExpression(pos);
    case 16:
      return deserializeClass(pos);
    case 17:
      return deserializeConditionalExpression(pos);
    case 18:
      return deserializeFunction(pos);
    case 19:
      return deserializeImportExpression(pos);
    case 20:
      return deserializeLogicalExpression(pos);
    case 21:
      return deserializeNewExpression(pos);
    case 22:
      return deserializeObjectExpression(pos);
    case 23:
      return deserializeParenthesizedExpression(pos);
    case 24:
      return deserializeSequenceExpression(pos);
    case 25:
      return deserializeTaggedTemplateExpression(pos);
    case 26:
      return deserializeThisExpression(pos);
    case 27:
      return deserializeUnaryExpression(pos);
    case 28:
      return deserializeUpdateExpression(pos);
    case 29:
      return deserializeYieldExpression(pos);
    case 30:
      return deserializePrivateInExpression(pos);
    case 31:
      return deserializeImportMeta(pos);
    case 32:
      return deserializeNewTarget(pos);
    case 33:
      return deserializeJSXElement(pos);
    case 34:
      return deserializeJSXFragment(pos);
    case 35:
      return deserializeTSAsExpression(pos);
    case 36:
      return deserializeTSSatisfiesExpression(pos);
    case 37:
      return deserializeTSTypeAssertion(pos);
    case 38:
      return deserializeTSNonNullExpression(pos);
    case 39:
      return deserializeTSInstantiationExpression(pos);
    case 40:
      return deserializeV8IntrinsicExpression(pos);
    case 48:
      return deserializeComputedMemberExpression(pos);
    case 49:
      return deserializeStaticMemberExpression(pos);
    case 50:
      return deserializePrivateFieldExpression(pos);
    case 64:
      return deserializeSpreadElement(pos);
    case 65:
      return deserializeElision(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for ArrayExpressionElement`);
  }
}

function deserializeElision(pos) {
  return null;
}

function deserializeObjectExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ObjectExpression"),
      (node$0.properties = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.properties = deserializeVecObjectPropertyKind(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeObjectPropertyKind(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeObjectProperty(pos);
    case 1:
      return deserializeObjectMethodProperty(pos);
    case 2:
      return deserializeSpreadElement(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for ObjectPropertyKind`);
  }
}

function deserializeObjectProperty(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "Property"),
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
      node$0));
  node.key = deserializePropertyKey(pos + 16);
  node.value = deserializeExpression(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeObjectMethodProperty(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "Property"),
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
      node$0));
  node.key = deserializePropertyKey(pos + 16);
  node.value = deserializeFunction(int32[(pos >> 2) + 8]);
  parent = previousParent;
  return node;
}

function deserializeObjectMethodKind(pos) {
  switch (uint8[pos]) {
    case 0:
      return "init";
    case 1:
      return "get";
    case 2:
      return "set";
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for ObjectMethodKind`);
  }
}

function deserializePropertyKey(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeBooleanLiteral(pos);
    case 1:
      return deserializeNullLiteral(pos);
    case 2:
      return deserializeNumericLiteral(pos);
    case 3:
      return deserializeBigIntLiteral(pos);
    case 4:
      return deserializeRegExpLiteral(pos);
    case 5:
      return deserializeStringLiteral(pos);
    case 6:
      return deserializeTemplateLiteral(pos);
    case 7:
      return deserializeIdentifierReference(pos);
    case 8:
      return deserializeSuper(pos);
    case 9:
      return deserializeArrayExpression(pos);
    case 10:
      return deserializeArrowFunctionExpression(pos);
    case 11:
      return deserializeAssignmentExpression(pos);
    case 12:
      return deserializeAwaitExpression(pos);
    case 13:
      return deserializeBinaryExpression(pos);
    case 14:
      return deserializeCallExpression(pos);
    case 15:
      return deserializeChainExpression(pos);
    case 16:
      return deserializeClass(pos);
    case 17:
      return deserializeConditionalExpression(pos);
    case 18:
      return deserializeFunction(pos);
    case 19:
      return deserializeImportExpression(pos);
    case 20:
      return deserializeLogicalExpression(pos);
    case 21:
      return deserializeNewExpression(pos);
    case 22:
      return deserializeObjectExpression(pos);
    case 23:
      return deserializeParenthesizedExpression(pos);
    case 24:
      return deserializeSequenceExpression(pos);
    case 25:
      return deserializeTaggedTemplateExpression(pos);
    case 26:
      return deserializeThisExpression(pos);
    case 27:
      return deserializeUnaryExpression(pos);
    case 28:
      return deserializeUpdateExpression(pos);
    case 29:
      return deserializeYieldExpression(pos);
    case 30:
      return deserializePrivateInExpression(pos);
    case 31:
      return deserializeImportMeta(pos);
    case 32:
      return deserializeNewTarget(pos);
    case 33:
      return deserializeJSXElement(pos);
    case 34:
      return deserializeJSXFragment(pos);
    case 35:
      return deserializeTSAsExpression(pos);
    case 36:
      return deserializeTSSatisfiesExpression(pos);
    case 37:
      return deserializeTSTypeAssertion(pos);
    case 38:
      return deserializeTSNonNullExpression(pos);
    case 39:
      return deserializeTSInstantiationExpression(pos);
    case 40:
      return deserializeV8IntrinsicExpression(pos);
    case 48:
      return deserializeComputedMemberExpression(pos);
    case 49:
      return deserializeStaticMemberExpression(pos);
    case 50:
      return deserializePrivateFieldExpression(pos);
    case 64:
      return deserializeIdentifierName(pos);
    case 65:
      return deserializeStringLiteral(pos);
    case 66:
      return deserializeNumericLiteral(pos);
    case 67:
      return deserializeBigIntLiteral(pos);
    case 68:
      return deserializePrivateIdentifier(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for PropertyKey`);
  }
}

function deserializeTemplateLiteral(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TemplateLiteral"),
      (node$0.quasis = null),
      (node$0.expressions = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.quasis = deserializeVecTemplateElement(pos + 16);
  node.expressions = deserializeVecExpression(pos + 40);
  parent = previousParent;
  return node;
}

function deserializeTaggedTemplateExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TaggedTemplateExpression"),
      (node$0.tag = null),
      (node$0.typeArguments = null),
      (node$0.quasi = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.tag = deserializeExpression(pos + 16);
  node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
  node.quasi = deserializeTemplateLiteral(pos + 40);
  parent = previousParent;
  return node;
}

function deserializeTemplateElement(pos) {
  let node$0,
    tail = uint8[pos + 12] === 1,
    start = int32[pos >> 2] - 1,
    end = int32[(pos >> 2) + 1] + 2 - tail,
    value = deserializeTemplateElementValue(pos + 16);
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "TemplateElement"),
    (node$0.value = value),
    (node$0.tail = tail),
    (node$0.start = start),
    (node$0.end = end),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeTemplateElementValue(pos) {
  return {
    raw: deserializeStr(pos),
    cooked: deserializeOptionJSStr(pos + 16),
  };
}

function deserializeComputedMemberExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "MemberExpression"),
      (node$0.object = null),
      (node$0.property = null),
      (node$0.optional = uint8[pos + 12] === 1),
      (node$0.computed = true),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.object = deserializeExpression(pos + 16);
  node.property = deserializeExpression(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeStaticMemberExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "MemberExpression"),
      (node$0.object = null),
      (node$0.property = null),
      (node$0.optional = uint8[pos + 12] === 1),
      (node$0.computed = false),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.object = deserializeExpression(pos + 16);
  node.property = deserializeIdentifierName(pos + 32);
  parent = previousParent;
  return node;
}

function deserializePrivateFieldExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "MemberExpression"),
      (node$0.object = null),
      (node$0.property = null),
      (node$0.optional = uint8[pos + 12] === 1),
      (node$0.computed = false),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.object = deserializeExpression(pos + 16);
  node.property = deserializePrivateIdentifier(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeCallExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "CallExpression"),
      (node$0.callee = null),
      (node$0.typeArguments = null),
      (node$0.arguments = null),
      (node$0.optional = uint8[pos + 12] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.callee = deserializeExpression(pos + 16);
  node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
  node.arguments = deserializeVecArgument(pos + 40);
  parent = previousParent;
  return node;
}

function deserializeNewExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "NewExpression"),
      (node$0.callee = null),
      (node$0.typeArguments = null),
      (node$0.arguments = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.callee = deserializeExpression(pos + 16);
  node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
  node.arguments = deserializeVecArgument(pos + 40);
  parent = previousParent;
  return node;
}

function deserializeImportMeta(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "MetaProperty"),
      (node$0.meta = null),
      (node$0.property = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    importStart = int32[pos >> 2],
    importEnd = int32[(pos >> 2) + 1] === 0 ? 0 : importStart + 6,
    importIdent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "Identifier"),
      (node$0.decorators = []),
      (node$0.name = "import"),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = importStart),
      (node$0.end = importEnd),
      (node$0.range = [importStart, importEnd]),
      (node$0.parent = parent),
      node$0),
    metaEnd = int32[(pos >> 2) + 1],
    metaStart = metaEnd === 0 ? 0 : metaEnd - 4,
    metaIdent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "Identifier"),
      (node$0.decorators = []),
      (node$0.name = "meta"),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = metaStart),
      (node$0.end = metaEnd),
      (node$0.range = [metaStart, metaEnd]),
      (node$0.parent = parent),
      node$0);
  node.meta = importIdent;
  node.property = metaIdent;
  parent = previousParent;
  return node;
}

function deserializeNewTarget(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "MetaProperty"),
      (node$0.meta = null),
      (node$0.property = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    newStart = int32[pos >> 2],
    newEnd = int32[(pos >> 2) + 1] === 0 ? 0 : newStart + 3,
    newIdent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "Identifier"),
      (node$0.decorators = []),
      (node$0.name = "new"),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = newStart),
      (node$0.end = newEnd),
      (node$0.range = [newStart, newEnd]),
      (node$0.parent = parent),
      node$0),
    targetEnd = int32[(pos >> 2) + 1],
    targetStart = targetEnd === 0 ? 0 : targetEnd - 6,
    targetIdent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "Identifier"),
      (node$0.decorators = []),
      (node$0.name = "target"),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = targetStart),
      (node$0.end = targetEnd),
      (node$0.range = [targetStart, targetEnd]),
      (node$0.parent = parent),
      node$0);
  node.meta = newIdent;
  node.property = targetIdent;
  parent = previousParent;
  return node;
}

function deserializeSpreadElement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "SpreadElement"),
      (node$0.argument = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.argument = deserializeExpression(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeArgument(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeBooleanLiteral(pos);
    case 1:
      return deserializeNullLiteral(pos);
    case 2:
      return deserializeNumericLiteral(pos);
    case 3:
      return deserializeBigIntLiteral(pos);
    case 4:
      return deserializeRegExpLiteral(pos);
    case 5:
      return deserializeStringLiteral(pos);
    case 6:
      return deserializeTemplateLiteral(pos);
    case 7:
      return deserializeIdentifierReference(pos);
    case 8:
      return deserializeSuper(pos);
    case 9:
      return deserializeArrayExpression(pos);
    case 10:
      return deserializeArrowFunctionExpression(pos);
    case 11:
      return deserializeAssignmentExpression(pos);
    case 12:
      return deserializeAwaitExpression(pos);
    case 13:
      return deserializeBinaryExpression(pos);
    case 14:
      return deserializeCallExpression(pos);
    case 15:
      return deserializeChainExpression(pos);
    case 16:
      return deserializeClass(pos);
    case 17:
      return deserializeConditionalExpression(pos);
    case 18:
      return deserializeFunction(pos);
    case 19:
      return deserializeImportExpression(pos);
    case 20:
      return deserializeLogicalExpression(pos);
    case 21:
      return deserializeNewExpression(pos);
    case 22:
      return deserializeObjectExpression(pos);
    case 23:
      return deserializeParenthesizedExpression(pos);
    case 24:
      return deserializeSequenceExpression(pos);
    case 25:
      return deserializeTaggedTemplateExpression(pos);
    case 26:
      return deserializeThisExpression(pos);
    case 27:
      return deserializeUnaryExpression(pos);
    case 28:
      return deserializeUpdateExpression(pos);
    case 29:
      return deserializeYieldExpression(pos);
    case 30:
      return deserializePrivateInExpression(pos);
    case 31:
      return deserializeImportMeta(pos);
    case 32:
      return deserializeNewTarget(pos);
    case 33:
      return deserializeJSXElement(pos);
    case 34:
      return deserializeJSXFragment(pos);
    case 35:
      return deserializeTSAsExpression(pos);
    case 36:
      return deserializeTSSatisfiesExpression(pos);
    case 37:
      return deserializeTSTypeAssertion(pos);
    case 38:
      return deserializeTSNonNullExpression(pos);
    case 39:
      return deserializeTSInstantiationExpression(pos);
    case 40:
      return deserializeV8IntrinsicExpression(pos);
    case 48:
      return deserializeComputedMemberExpression(pos);
    case 49:
      return deserializeStaticMemberExpression(pos);
    case 50:
      return deserializePrivateFieldExpression(pos);
    case 64:
      return deserializeSpreadElement(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for Argument`);
  }
}

function deserializeUpdateExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "UpdateExpression"),
      (node$0.operator = deserializeUpdateOperator(pos + 12)),
      (node$0.prefix = uint8[pos + 13] === 1),
      (node$0.argument = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.argument = deserializeSimpleAssignmentTarget(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeUnaryExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "UnaryExpression"),
      (node$0.operator = deserializeUnaryOperator(pos + 12)),
      (node$0.argument = null),
      (node$0.prefix = true),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.argument = deserializeExpression(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeBinaryExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "BinaryExpression"),
      (node$0.left = null),
      (node$0.operator = deserializeBinaryOperator(pos + 12)),
      (node$0.right = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.left = deserializeExpression(pos + 16);
  node.right = deserializeExpression(pos + 32);
  parent = previousParent;
  return node;
}

function deserializePrivateInExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "BinaryExpression"),
      (node$0.left = null),
      (node$0.operator = "in"),
      (node$0.right = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.left = deserializePrivateIdentifier(pos + 16);
  node.right = deserializeExpression(pos + 48);
  parent = previousParent;
  return node;
}

function deserializeLogicalExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "LogicalExpression"),
      (node$0.left = null),
      (node$0.operator = deserializeLogicalOperator(pos + 12)),
      (node$0.right = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.left = deserializeExpression(pos + 16);
  node.right = deserializeExpression(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeConditionalExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ConditionalExpression"),
      (node$0.test = null),
      (node$0.consequent = null),
      (node$0.alternate = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.test = deserializeExpression(pos + 16);
  node.consequent = deserializeExpression(pos + 32);
  node.alternate = deserializeExpression(pos + 48);
  parent = previousParent;
  return node;
}

function deserializeAssignmentExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "AssignmentExpression"),
      (node$0.operator = deserializeAssignmentOperator(pos + 12)),
      (node$0.left = null),
      (node$0.right = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.left = deserializeAssignmentTarget(pos + 16);
  node.right = deserializeExpression(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeAssignmentTarget(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeIdentifierReference(pos);
    case 1:
      return deserializeTSAsExpression(pos);
    case 2:
      return deserializeTSSatisfiesExpression(pos);
    case 3:
      return deserializeTSNonNullExpression(pos);
    case 4:
      return deserializeTSTypeAssertion(pos);
    case 8:
      return deserializeArrayAssignmentTarget(pos);
    case 9:
      return deserializeObjectAssignmentTarget(pos);
    case 48:
      return deserializeComputedMemberExpression(pos);
    case 49:
      return deserializeStaticMemberExpression(pos);
    case 50:
      return deserializePrivateFieldExpression(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for AssignmentTarget`);
  }
}

function deserializeSimpleAssignmentTarget(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeIdentifierReference(pos);
    case 1:
      return deserializeTSAsExpression(pos);
    case 2:
      return deserializeTSSatisfiesExpression(pos);
    case 3:
      return deserializeTSNonNullExpression(pos);
    case 4:
      return deserializeTSTypeAssertion(pos);
    case 48:
      return deserializeComputedMemberExpression(pos);
    case 49:
      return deserializeStaticMemberExpression(pos);
    case 50:
      return deserializePrivateFieldExpression(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for SimpleAssignmentTarget`);
  }
}

function deserializeArrayAssignmentTarget(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ArrayPattern"),
      (node$0.decorators = []),
      (node$0.elements = null),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    elements = deserializeVecArrayAssignmentTargetElement(pos + 16),
    rest = deserializeOptionBoxAssignmentTargetRest(pos + 40);
  rest !== null && elements.push(rest);
  node.elements = elements;
  parent = previousParent;
  return node;
}

function deserializeObjectAssignmentTarget(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ObjectPattern"),
      (node$0.decorators = []),
      (node$0.properties = null),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    properties = deserializeVecAssignmentTargetProperty(pos + 16),
    rest = deserializeOptionBoxAssignmentTargetRest(pos + 40);
  rest !== null && properties.push(rest);
  node.properties = properties;
  parent = previousParent;
  return node;
}

function deserializeAssignmentTargetRest(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "RestElement"),
      (node$0.decorators = []),
      (node$0.argument = null),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.value = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.argument = deserializeAssignmentTarget(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeArrayAssignmentTargetElement(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeIdentifierReference(pos);
    case 1:
      return deserializeTSAsExpression(pos);
    case 2:
      return deserializeTSSatisfiesExpression(pos);
    case 3:
      return deserializeTSNonNullExpression(pos);
    case 4:
      return deserializeTSTypeAssertion(pos);
    case 8:
      return deserializeArrayAssignmentTarget(pos);
    case 9:
      return deserializeObjectAssignmentTarget(pos);
    case 16:
      return deserializeAssignmentTargetWithDefault(pos);
    case 48:
      return deserializeComputedMemberExpression(pos);
    case 49:
      return deserializeStaticMemberExpression(pos);
    case 50:
      return deserializePrivateFieldExpression(pos);
    case 65:
      return deserializeElision(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for ArrayAssignmentTargetElement`);
  }
}

function deserializeAssignmentTargetMaybeDefault(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeIdentifierReference(pos);
    case 1:
      return deserializeTSAsExpression(pos);
    case 2:
      return deserializeTSSatisfiesExpression(pos);
    case 3:
      return deserializeTSNonNullExpression(pos);
    case 4:
      return deserializeTSTypeAssertion(pos);
    case 8:
      return deserializeArrayAssignmentTarget(pos);
    case 9:
      return deserializeObjectAssignmentTarget(pos);
    case 16:
      return deserializeAssignmentTargetWithDefault(pos);
    case 48:
      return deserializeComputedMemberExpression(pos);
    case 49:
      return deserializeStaticMemberExpression(pos);
    case 50:
      return deserializePrivateFieldExpression(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for AssignmentTargetMaybeDefault`);
  }
}

function deserializeAssignmentTargetWithDefault(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "AssignmentPattern"),
      (node$0.decorators = []),
      (node$0.left = null),
      (node$0.right = null),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.left = deserializeAssignmentTarget(pos + 16);
  node.right = deserializeExpression(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeAssignmentTargetProperty(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeAssignmentTargetPropertyIdentifier(pos);
    case 1:
      return deserializeAssignmentTargetPropertyProperty(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for AssignmentTargetProperty`);
  }
}

function deserializeAssignmentTargetPropertyIdentifier(pos) {
  let node$0,
    start = int32[pos >> 2],
    end = int32[(pos >> 2) + 1],
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "Property"),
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
    keyStart,
    keyEnd,
    value =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "Identifier"),
      (node$0.decorators = []),
      (node$0.name = key.name),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = keyStart = key.start),
      (node$0.end = keyEnd = key.end),
      (node$0.range = [keyStart, keyEnd]),
      (node$0.parent = parent),
      node$0),
    init = deserializeOptionExpression(pos + 48);
  if (init !== null) {
    let left = value;
    value =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "AssignmentPattern"),
      (node$0.decorators = []),
      (node$0.left = left),
      (node$0.right = init),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start),
      (node$0.end = end),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0);
    left.parent = value;
    init.parent = value;
  }
  node.key = key;
  node.value = value;
  parent = previousParent;
  return node;
}

function deserializeAssignmentTargetPropertyProperty(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "Property"),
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
      node$0));
  node.key = deserializePropertyKey(pos + 16);
  node.value = deserializeAssignmentTargetMaybeDefault(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeSequenceExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "SequenceExpression"),
      (node$0.expressions = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.expressions = deserializeVecExpression(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeSuper(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "Super"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeAwaitExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "AwaitExpression"),
      (node$0.argument = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.argument = deserializeExpression(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeChainExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ChainExpression"),
      (node$0.expression = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.expression = deserializeChainElement(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeChainElement(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeCallExpression(pos);
    case 1:
      return deserializeTSNonNullExpression(pos);
    case 48:
      return deserializeComputedMemberExpression(pos);
    case 49:
      return deserializeStaticMemberExpression(pos);
    case 50:
      return deserializePrivateFieldExpression(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for ChainElement`);
  }
}

function deserializeParenthesizedExpression(pos) {
  let node;
  node = deserializeExpression(pos + 16);
  return node;
}

function deserializeStatement(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeBlockStatement(pos);
    case 1:
      return deserializeBreakStatement(pos);
    case 2:
      return deserializeContinueStatement(pos);
    case 3:
      return deserializeDebuggerStatement(pos);
    case 4:
      return deserializeDoWhileStatement(pos);
    case 5:
      return deserializeEmptyStatement(pos);
    case 6:
      return deserializeExpressionStatement(pos);
    case 7:
      return deserializeForInStatement(pos);
    case 8:
      return deserializeForOfStatement(pos);
    case 9:
      return deserializeForStatement(pos);
    case 10:
      return deserializeIfStatement(pos);
    case 11:
      return deserializeLabeledStatement(pos);
    case 12:
      return deserializeReturnStatement(pos);
    case 13:
      return deserializeSwitchStatement(pos);
    case 14:
      return deserializeThrowStatement(pos);
    case 15:
      return deserializeTryStatement(pos);
    case 16:
      return deserializeWhileStatement(pos);
    case 17:
      return deserializeWithStatement(pos);
    case 32:
      return deserializeVariableDeclaration(pos);
    case 33:
      return deserializeFunction(pos);
    case 34:
      return deserializeClass(pos);
    case 35:
      return deserializeTSTypeAliasDeclaration(pos);
    case 36:
      return deserializeTSInterfaceDeclaration(pos);
    case 37:
      return deserializeTSEnumDeclaration(pos);
    case 38:
      return deserializeTSExternalModuleDeclaration(pos);
    case 39:
      return deserializeTSNamespaceDeclaration(pos);
    case 40:
      return deserializeTSGlobalDeclaration(pos);
    case 41:
      return deserializeTSImportEqualsDeclaration(pos);
    case 64:
      return deserializeImportDeclaration(pos);
    case 65:
      return deserializeExportAllDeclaration(pos);
    case 66:
      return deserializeExportDefaultDeclaration(pos);
    case 67:
      return deserializeExportDeclaration(pos);
    case 68:
      return deserializeExportNamedDeclaration(pos);
    case 69:
      return deserializeExportFromDeclaration(pos);
    case 70:
      return deserializeTSExportAssignment(pos);
    case 71:
      return deserializeTSNamespaceExportDeclaration(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for Statement`);
  }
}

function deserializeDirective(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ExpressionStatement"),
      (node$0.expression = null),
      (node$0.directive = deserializeStr(pos + 64)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.expression = deserializeStringLiteral(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeBlockStatement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "BlockStatement"),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.body = deserializeVecStatement(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeDeclaration(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 32:
      return deserializeVariableDeclaration(pos);
    case 33:
      return deserializeFunction(pos);
    case 34:
      return deserializeClass(pos);
    case 35:
      return deserializeTSTypeAliasDeclaration(pos);
    case 36:
      return deserializeTSInterfaceDeclaration(pos);
    case 37:
      return deserializeTSEnumDeclaration(pos);
    case 38:
      return deserializeTSExternalModuleDeclaration(pos);
    case 39:
      return deserializeTSNamespaceDeclaration(pos);
    case 40:
      return deserializeTSGlobalDeclaration(pos);
    case 41:
      return deserializeTSImportEqualsDeclaration(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for Declaration`);
  }
}

function deserializeVariableDeclaration(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "VariableDeclaration"),
      (node$0.kind = deserializeVariableDeclarationKind(pos + 12)),
      (node$0.declarations = null),
      (node$0.declare = uint8[pos + 13] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.declarations = deserializeVecVariableDeclarator(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeVariableDeclarationKind(pos) {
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
      throw Error(`Unexpected discriminant ${uint8[pos]} for VariableDeclarationKind`);
  }
}

function deserializeVariableDeclarator(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "VariableDeclarator"),
      (node$0.id = null),
      (node$0.init = null),
      (node$0.definite = uint8[pos + 12] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    pattern = deserializeBindingPattern(pos + 16);
  {
    let previousParent = parent;
    parent = pattern;
    let typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    if (typeAnnotation !== null) {
      pattern.typeAnnotation = typeAnnotation;
      pattern.range[1] = pattern.end = typeAnnotation.end;
    }
    parent = previousParent;
  }
  node.id = pattern;
  node.init = deserializeOptionExpression(pos + 40);
  parent = previousParent;
  return node;
}

function deserializeEmptyStatement(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "EmptyStatement"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeExpressionStatement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ExpressionStatement"),
      (node$0.expression = null),
      (node$0.directive = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.expression = deserializeExpression(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeIfStatement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "IfStatement"),
      (node$0.test = null),
      (node$0.consequent = null),
      (node$0.alternate = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.test = deserializeExpression(pos + 16);
  node.consequent = deserializeStatement(pos + 32);
  node.alternate = deserializeOptionStatement(pos + 48);
  parent = previousParent;
  return node;
}

function deserializeDoWhileStatement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "DoWhileStatement"),
      (node$0.body = null),
      (node$0.test = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.body = deserializeStatement(pos + 16);
  node.test = deserializeExpression(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeWhileStatement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "WhileStatement"),
      (node$0.test = null),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.test = deserializeExpression(pos + 16);
  node.body = deserializeStatement(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeForStatement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ForStatement"),
      (node$0.init = null),
      (node$0.test = null),
      (node$0.update = null),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.init = deserializeOptionForStatementInit(pos + 16);
  node.test = deserializeOptionExpression(pos + 32);
  node.update = deserializeOptionExpression(pos + 48);
  node.body = deserializeStatement(pos + 64);
  parent = previousParent;
  return node;
}

function deserializeForStatementInit(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeBooleanLiteral(pos);
    case 1:
      return deserializeNullLiteral(pos);
    case 2:
      return deserializeNumericLiteral(pos);
    case 3:
      return deserializeBigIntLiteral(pos);
    case 4:
      return deserializeRegExpLiteral(pos);
    case 5:
      return deserializeStringLiteral(pos);
    case 6:
      return deserializeTemplateLiteral(pos);
    case 7:
      return deserializeIdentifierReference(pos);
    case 8:
      return deserializeSuper(pos);
    case 9:
      return deserializeArrayExpression(pos);
    case 10:
      return deserializeArrowFunctionExpression(pos);
    case 11:
      return deserializeAssignmentExpression(pos);
    case 12:
      return deserializeAwaitExpression(pos);
    case 13:
      return deserializeBinaryExpression(pos);
    case 14:
      return deserializeCallExpression(pos);
    case 15:
      return deserializeChainExpression(pos);
    case 16:
      return deserializeClass(pos);
    case 17:
      return deserializeConditionalExpression(pos);
    case 18:
      return deserializeFunction(pos);
    case 19:
      return deserializeImportExpression(pos);
    case 20:
      return deserializeLogicalExpression(pos);
    case 21:
      return deserializeNewExpression(pos);
    case 22:
      return deserializeObjectExpression(pos);
    case 23:
      return deserializeParenthesizedExpression(pos);
    case 24:
      return deserializeSequenceExpression(pos);
    case 25:
      return deserializeTaggedTemplateExpression(pos);
    case 26:
      return deserializeThisExpression(pos);
    case 27:
      return deserializeUnaryExpression(pos);
    case 28:
      return deserializeUpdateExpression(pos);
    case 29:
      return deserializeYieldExpression(pos);
    case 30:
      return deserializePrivateInExpression(pos);
    case 31:
      return deserializeImportMeta(pos);
    case 32:
      return deserializeNewTarget(pos);
    case 33:
      return deserializeJSXElement(pos);
    case 34:
      return deserializeJSXFragment(pos);
    case 35:
      return deserializeTSAsExpression(pos);
    case 36:
      return deserializeTSSatisfiesExpression(pos);
    case 37:
      return deserializeTSTypeAssertion(pos);
    case 38:
      return deserializeTSNonNullExpression(pos);
    case 39:
      return deserializeTSInstantiationExpression(pos);
    case 40:
      return deserializeV8IntrinsicExpression(pos);
    case 48:
      return deserializeComputedMemberExpression(pos);
    case 49:
      return deserializeStaticMemberExpression(pos);
    case 50:
      return deserializePrivateFieldExpression(pos);
    case 64:
      return deserializeVariableDeclaration(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for ForStatementInit`);
  }
}

function deserializeForInStatement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ForInStatement"),
      (node$0.left = null),
      (node$0.right = null),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.left = deserializeForStatementLeft(pos + 16);
  node.right = deserializeExpression(pos + 32);
  node.body = deserializeStatement(pos + 48);
  parent = previousParent;
  return node;
}

function deserializeForStatementLeft(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeIdentifierReference(pos);
    case 1:
      return deserializeTSAsExpression(pos);
    case 2:
      return deserializeTSSatisfiesExpression(pos);
    case 3:
      return deserializeTSNonNullExpression(pos);
    case 4:
      return deserializeTSTypeAssertion(pos);
    case 8:
      return deserializeArrayAssignmentTarget(pos);
    case 9:
      return deserializeObjectAssignmentTarget(pos);
    case 16:
      return deserializeVariableDeclaration(pos);
    case 48:
      return deserializeComputedMemberExpression(pos);
    case 49:
      return deserializeStaticMemberExpression(pos);
    case 50:
      return deserializePrivateFieldExpression(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for ForStatementLeft`);
  }
}

function deserializeForOfStatement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ForOfStatement"),
      (node$0.await = uint8[pos + 64] === 1),
      (node$0.left = null),
      (node$0.right = null),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.left = deserializeForStatementLeft(pos + 16);
  node.right = deserializeExpression(pos + 32);
  node.body = deserializeStatement(pos + 48);
  parent = previousParent;
  return node;
}

function deserializeContinueStatement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ContinueStatement"),
      (node$0.label = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.label = deserializeOptionLabelIdentifier(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeBreakStatement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "BreakStatement"),
      (node$0.label = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.label = deserializeOptionLabelIdentifier(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeReturnStatement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ReturnStatement"),
      (node$0.argument = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.argument = deserializeOptionExpression(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeWithStatement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "WithStatement"),
      (node$0.object = null),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.object = deserializeExpression(pos + 16);
  node.body = deserializeStatement(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeSwitchStatement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "SwitchStatement"),
      (node$0.discriminant = null),
      (node$0.cases = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.discriminant = deserializeExpression(pos + 16);
  node.cases = deserializeVecSwitchCase(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeSwitchCase(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "SwitchCase"),
      (node$0.test = null),
      (node$0.consequent = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.test = deserializeOptionExpression(pos + 16);
  node.consequent = deserializeVecStatement(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeLabeledStatement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "LabeledStatement"),
      (node$0.label = null),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.label = deserializeLabelIdentifier(pos + 16);
  node.body = deserializeStatement(pos + 48);
  parent = previousParent;
  return node;
}

function deserializeThrowStatement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ThrowStatement"),
      (node$0.argument = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.argument = deserializeExpression(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTryStatement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TryStatement"),
      (node$0.block = null),
      (node$0.handler = null),
      (node$0.finalizer = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.block = deserializeBlockStatement(int32[(pos >> 2) + 4]);
  node.handler = deserializeOptionBoxCatchClause(pos + 24);
  node.finalizer = deserializeOptionBoxBlockStatement(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeCatchClause(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "CatchClause"),
      (node$0.param = null),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.param = deserializeOptionCatchParameter(pos + 16);
  node.body = deserializeBlockStatement(int32[(pos >> 2) + 14]);
  parent = previousParent;
  return node;
}

function deserializeCatchParameter(pos) {
  let previousParent = parent,
    pattern = deserializeBindingPattern(pos + 16);
  {
    parent = pattern;
    let typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    pattern.typeAnnotation = typeAnnotation;
    if (typeAnnotation !== null) {
      pattern.end = typeAnnotation.end;
      pattern.range[1] = typeAnnotation.end;
    }
    parent = previousParent;
  }
  return pattern;
}

function deserializeDebuggerStatement(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "DebuggerStatement"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeBindingPattern(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeBindingIdentifier(pos);
    case 1:
      return deserializeObjectPattern(pos);
    case 2:
      return deserializeArrayPattern(pos);
    case 3:
      return deserializeAssignmentPattern(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for BindingPattern`);
  }
}

function deserializeAssignmentPattern(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "AssignmentPattern"),
      (node$0.decorators = []),
      (node$0.left = null),
      (node$0.right = null),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.left = deserializeBindingPattern(pos + 16);
  node.right = deserializeExpression(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeObjectPattern(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ObjectPattern"),
      (node$0.decorators = []),
      (node$0.properties = null),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    properties = deserializeVecBindingProperty(pos + 16),
    rest = deserializeOptionBoxBindingRestElement(pos + 40);
  rest !== null && properties.push(rest);
  node.properties = properties;
  parent = previousParent;
  return node;
}

function deserializeBindingProperty(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "Property"),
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
      node$0));
  node.key = deserializePropertyKey(pos + 16);
  node.value = deserializeBindingPattern(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeArrayPattern(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ArrayPattern"),
      (node$0.decorators = []),
      (node$0.elements = null),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    elements = deserializeVecArrayPatternElement(pos + 16),
    rest = deserializeOptionBoxBindingRestElement(pos + 40);
  rest !== null && elements.push(rest);
  node.elements = elements;
  parent = previousParent;
  return node;
}

function deserializeArrayPatternElement(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeBindingIdentifier(pos);
    case 1:
      return deserializeObjectPattern(pos);
    case 2:
      return deserializeArrayPattern(pos);
    case 3:
      return deserializeAssignmentPattern(pos);
    case 65:
      return deserializeElision(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for ArrayPatternElement`);
  }
}

function deserializeBindingRestElement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "RestElement"),
      (node$0.decorators = []),
      (node$0.argument = null),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.value = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.argument = deserializeBindingPattern(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeFunction(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = deserializeFunctionType(pos + 88)),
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
      node$0)),
    params = deserializeFormalParameters(int32[(pos >> 2) + 16]);
  {
    let thisParam = deserializeOptionBoxTSThisParameter(pos + 56);
    thisParam !== null && params.unshift(thisParam);
  }
  node.id = deserializeOptionBindingIdentifier(pos + 16);
  node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 48);
  node.params = params;
  node.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 72);
  node.body = deserializeOptionBoxFunctionBody(pos + 80);
  parent = previousParent;
  return node;
}

function deserializeFunctionType(pos) {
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
      throw Error(`Unexpected discriminant ${uint8[pos]} for FunctionType`);
  }
}

function deserializeFormalParameters(pos) {
  let node$0,
    params = deserializeVecFormalParameter(pos + 16),
    restFieldPos32 = (pos >> 2) + 10;
  if (int32[restFieldPos32] !== 0 && int32[restFieldPos32 + 1] !== 0) {
    pos = int32[restFieldPos32];
    let start,
      end,
      previousParent = parent,
      rest = (parent =
        ((node$0 = Object.create(NodeProto)),
        (node$0.type = "RestElement"),
        (node$0.decorators = []),
        (node$0.argument = null),
        (node$0.optional = false),
        (node$0.typeAnnotation = null),
        (node$0.value = null),
        (node$0.start = start = int32[(pos >> 2) + 10]),
        (node$0.end = end = int32[(pos >> 2) + 11]),
        (node$0.range = [start, end]),
        (node$0.parent = previousParent),
        node$0));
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
}

function deserializeFormalParameter(pos) {
  let node$0,
    param,
    previousParent = parent,
    initializerFieldPos32 = (pos >> 2) + 16,
    hasInitializer = int32[initializerFieldPos32] !== 0 && int32[initializerFieldPos32 + 1] !== 0;
  {
    let accessibility = deserializeOptionTSAccessibility(pos + 13),
      readonly = uint8[pos + 14] === 1,
      override = uint8[pos + 15] === 1;
    if (accessibility === null && !readonly && !override) {
      let optional = uint8[pos + 12] === 1;
      if (hasInitializer) {
        let start, end;
        param = parent =
          ((node$0 = Object.create(NodeProto)),
          (node$0.type = "AssignmentPattern"),
          (node$0.decorators = null),
          (node$0.left = null),
          (node$0.right = null),
          (node$0.optional = optional),
          (node$0.typeAnnotation = null),
          (node$0.start = start = int32[pos >> 2]),
          (node$0.end = end = int32[(pos >> 2) + 1]),
          (node$0.range = [start, end]),
          (node$0.parent = previousParent),
          node$0);
        param.decorators = deserializeVecDecorator(pos + 16);
        param.left = deserializeBindingPattern(pos + 40);
        param.left.decorators = [];
        param.left.optional = false;
        parent = param.left;
        let leftTypeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
        param.left.typeAnnotation = leftTypeAnnotation;
        if (leftTypeAnnotation !== null) {
          param.left.end = leftTypeAnnotation.end;
          param.left.range[1] = leftTypeAnnotation.end;
        }
        parent = param;
        param.right = deserializeOptionBoxExpression(pos + 64);
      } else {
        param = deserializeBindingPattern(pos + 40);
        param.parent = previousParent;
        parent = param;
        param.decorators = deserializeVecDecorator(pos + 16);
        param.optional = optional;
        let typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
        param.typeAnnotation = typeAnnotation;
        if (typeAnnotation !== null) {
          param.end = typeAnnotation.end;
          param.range[1] = typeAnnotation.end;
        } else if (optional) {
          param.end = int32[(pos >> 2) + 1];
          param.range[1] = int32[(pos >> 2) + 1];
        }
        parent = previousParent;
      }
    } else {
      let start, end;
      param = parent =
        ((node$0 = Object.create(NodeProto)),
        (node$0.type = "TSParameterProperty"),
        (node$0.accessibility = accessibility),
        (node$0.decorators = null),
        (node$0.override = override),
        (node$0.parameter = null),
        (node$0.readonly = readonly),
        (node$0.static = false),
        (node$0.start = start = int32[pos >> 2]),
        (node$0.end = end = int32[(pos >> 2) + 1]),
        (node$0.range = [start, end]),
        (node$0.parent = previousParent),
        node$0);
      param.decorators = deserializeVecDecorator(pos + 16);
      if (hasInitializer) {
        let pattern = deserializeBindingPattern(pos + 40),
          initializer = deserializeOptionBoxExpression(pos + 64),
          assignStart,
          assignEnd,
          assignParam = (parent =
            ((node$0 = Object.create(NodeProto)),
            (node$0.type = "AssignmentPattern"),
            (node$0.decorators = []),
            (node$0.left = null),
            (node$0.right = null),
            (node$0.optional = false),
            (node$0.typeAnnotation = null),
            (node$0.start = assignStart = pattern.start),
            (node$0.end = assignEnd = initializer.end),
            (node$0.range = [assignStart, assignEnd]),
            (node$0.parent = param),
            node$0));
        assignParam.left = pattern;
        pattern.parent = assignParam;
        pattern.decorators = [];
        pattern.optional = false;
        parent = pattern;
        let patternTypeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
        pattern.typeAnnotation = patternTypeAnnotation;
        if (patternTypeAnnotation !== null) {
          pattern.end = patternTypeAnnotation.end;
          pattern.range[1] = patternTypeAnnotation.end;
        }
        parent = assignParam;
        assignParam.right = initializer;
        initializer !== null && (initializer.parent = assignParam);
        param.parameter = assignParam;
      } else {
        param.parameter = deserializeBindingPattern(pos + 40);
        param.parameter.decorators = [];
        let paramOptional = uint8[pos + 12] === 1;
        param.parameter.optional = paramOptional;
        parent = param.parameter;
        let paramTypeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
        param.parameter.typeAnnotation = paramTypeAnnotation;
        if (paramTypeAnnotation !== null) {
          param.parameter.end = paramTypeAnnotation.end;
          param.parameter.range[1] = paramTypeAnnotation.end;
        } else if (paramOptional) {
          let paramEnd = int32[(pos >> 2) + 1];
          param.parameter.end = paramEnd;
          param.parameter.range[1] = paramEnd;
        }
        parent = param;
      }
    }
  }
  parent = previousParent;
  return param;
}

function deserializeFunctionBody(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "BlockStatement"),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.body =
    int32[(pos >> 2) + 6] === 0
      ? deserializeVecStatement(pos + 40)
      : deserializeVecStatement(pos + 40, deserializeVecDirective(pos + 16));
  parent = previousParent;
  return node;
}

function deserializeArrowFunctionBody(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeBooleanLiteral(pos);
    case 1:
      return deserializeNullLiteral(pos);
    case 2:
      return deserializeNumericLiteral(pos);
    case 3:
      return deserializeBigIntLiteral(pos);
    case 4:
      return deserializeRegExpLiteral(pos);
    case 5:
      return deserializeStringLiteral(pos);
    case 6:
      return deserializeTemplateLiteral(pos);
    case 7:
      return deserializeIdentifierReference(pos);
    case 8:
      return deserializeSuper(pos);
    case 9:
      return deserializeArrayExpression(pos);
    case 10:
      return deserializeArrowFunctionExpression(pos);
    case 11:
      return deserializeAssignmentExpression(pos);
    case 12:
      return deserializeAwaitExpression(pos);
    case 13:
      return deserializeBinaryExpression(pos);
    case 14:
      return deserializeCallExpression(pos);
    case 15:
      return deserializeChainExpression(pos);
    case 16:
      return deserializeClass(pos);
    case 17:
      return deserializeConditionalExpression(pos);
    case 18:
      return deserializeFunction(pos);
    case 19:
      return deserializeImportExpression(pos);
    case 20:
      return deserializeLogicalExpression(pos);
    case 21:
      return deserializeNewExpression(pos);
    case 22:
      return deserializeObjectExpression(pos);
    case 23:
      return deserializeParenthesizedExpression(pos);
    case 24:
      return deserializeSequenceExpression(pos);
    case 25:
      return deserializeTaggedTemplateExpression(pos);
    case 26:
      return deserializeThisExpression(pos);
    case 27:
      return deserializeUnaryExpression(pos);
    case 28:
      return deserializeUpdateExpression(pos);
    case 29:
      return deserializeYieldExpression(pos);
    case 30:
      return deserializePrivateInExpression(pos);
    case 31:
      return deserializeImportMeta(pos);
    case 32:
      return deserializeNewTarget(pos);
    case 33:
      return deserializeJSXElement(pos);
    case 34:
      return deserializeJSXFragment(pos);
    case 35:
      return deserializeTSAsExpression(pos);
    case 36:
      return deserializeTSSatisfiesExpression(pos);
    case 37:
      return deserializeTSTypeAssertion(pos);
    case 38:
      return deserializeTSNonNullExpression(pos);
    case 39:
      return deserializeTSInstantiationExpression(pos);
    case 40:
      return deserializeV8IntrinsicExpression(pos);
    case 48:
      return deserializeComputedMemberExpression(pos);
    case 49:
      return deserializeStaticMemberExpression(pos);
    case 50:
      return deserializePrivateFieldExpression(pos);
    case 64:
      return deserializeFunctionBody(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for ArrowFunctionBody`);
  }
}

function deserializeArrowFunctionExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ArrowFunctionExpression"),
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
      node$0));
  node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
  node.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
  node.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 32);
  node.body = deserializeArrowFunctionBody(pos + 40);
  parent = previousParent;
  return node;
}

function deserializeYieldExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "YieldExpression"),
      (node$0.delegate = uint8[pos + 12] === 1),
      (node$0.argument = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.argument = deserializeOptionExpression(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeClass(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = deserializeClassType(pos + 136)),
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
      node$0)),
    superClass = deserializeOptionExpression(pos + 80);
  node.decorators = deserializeVecDecorator(pos + 16);
  node.id = deserializeOptionBindingIdentifier(pos + 40);
  node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 72);
  node.superClass = superClass;
  node.superTypeArguments =
    superClass === null
      ? null
      : deserializeOptionBoxTSTypeParameterInstantiation(pos + 80 + (pos + 16 - pos));
  node.implements = deserializeVecTSClassImplements(pos + 104);
  node.body = deserializeClassBody(int32[(pos >> 2) + 32]);
  parent = previousParent;
  return node;
}

function deserializeClassType(pos) {
  switch (uint8[pos]) {
    case 0:
      return "ClassDeclaration";
    case 1:
      return "ClassExpression";
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for ClassType`);
  }
}

function deserializeClassBody(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ClassBody"),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.body = deserializeVecClassElement(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeClassElement(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeStaticBlock(pos);
    case 1:
      return deserializeMethodDefinition(pos);
    case 2:
      return deserializePropertyDefinition(pos);
    case 3:
      return deserializeAccessorProperty(pos);
    case 4:
      return deserializeTSIndexSignature(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for ClassElement`);
  }
}

function deserializeMethodDefinition(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = deserializeMethodDefinitionType(pos + 12)),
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
      node$0));
  node.decorators = deserializeVecDecorator(pos + 16);
  node.key = deserializePropertyKey(pos + 40);
  node.value = deserializeFunction(int32[(pos >> 2) + 14]);
  parent = previousParent;
  return node;
}

function deserializeMethodDefinitionType(pos) {
  switch (uint8[pos]) {
    case 0:
      return "MethodDefinition";
    case 1:
      return "TSAbstractMethodDefinition";
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for MethodDefinitionType`);
  }
}

function deserializePropertyDefinition(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = deserializePropertyDefinitionType(pos + 12)),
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
      node$0));
  node.decorators = deserializeVecDecorator(pos + 16);
  node.key = deserializePropertyKey(pos + 40);
  node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
  node.value = deserializeOptionExpression(pos + 64);
  parent = previousParent;
  return node;
}

function deserializePropertyDefinitionType(pos) {
  switch (uint8[pos]) {
    case 0:
      return "PropertyDefinition";
    case 1:
      return "TSAbstractPropertyDefinition";
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for PropertyDefinitionType`);
  }
}

function deserializeMethodDefinitionKind(pos) {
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
      throw Error(`Unexpected discriminant ${uint8[pos]} for MethodDefinitionKind`);
  }
}

function deserializePrivateIdentifier(pos) {
  let node$0,
    start = int32[pos >> 2],
    end = int32[(pos >> 2) + 1];
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "PrivateIdentifier"),
    (node$0.name =
      int32[(pos >> 2) + 4] >= sourceStartPos
        ? sourceText.slice(start + 1, end)
        : deserializeStr(pos + 16)),
    (node$0.start = start),
    (node$0.end = end),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeStaticBlock(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "StaticBlock"),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.body = deserializeVecStatement(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeAccessorPropertyType(pos) {
  switch (uint8[pos]) {
    case 0:
      return "AccessorProperty";
    case 1:
      return "TSAbstractAccessorProperty";
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for AccessorPropertyType`);
  }
}

function deserializeAccessorProperty(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = deserializeAccessorPropertyType(pos + 12)),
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
      node$0));
  node.decorators = deserializeVecDecorator(pos + 16);
  node.key = deserializePropertyKey(pos + 40);
  node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
  node.value = deserializeOptionExpression(pos + 64);
  parent = previousParent;
  return node;
}

function deserializeImportExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ImportExpression"),
      (node$0.source = null),
      (node$0.options = null),
      (node$0.phase = deserializeOptionImportPhase(pos + 12)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.source = deserializeExpression(pos + 16);
  node.options = deserializeOptionExpression(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeImportDeclaration(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ImportDeclaration"),
      (node$0.specifiers = null),
      (node$0.source = null),
      (node$0.phase = deserializeOptionImportPhase(pos + 12)),
      (node$0.attributes = null),
      (node$0.importKind = deserializeImportOrExportKind(pos + 13)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    specifiers = deserializeOptionVecImportDeclarationSpecifier(pos + 16);
  specifiers === null && (specifiers = []);
  let withClause = deserializeOptionBoxWithClause(pos + 88);
  node.specifiers = specifiers;
  node.source = deserializeStringLiteral(pos + 40);
  node.attributes = withClause === null ? [] : withClause.attributes;
  parent = previousParent;
  return node;
}

function deserializeImportPhase(pos) {
  switch (uint8[pos]) {
    case 0:
      return "source";
    case 1:
      return "defer";
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for ImportPhase`);
  }
}

function deserializeImportDeclarationSpecifier(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeImportSpecifier(pos);
    case 1:
      return deserializeImportDefaultSpecifier(pos);
    case 2:
      return deserializeImportNamespaceSpecifier(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for ImportDeclarationSpecifier`);
  }
}

function deserializeImportSpecifier(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ImportSpecifier"),
      (node$0.imported = null),
      (node$0.local = null),
      (node$0.importKind = deserializeImportOrExportKind(pos + 12)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.imported = deserializeModuleExportName(pos + 16);
  node.local = deserializeBindingIdentifier(pos + 72);
  parent = previousParent;
  return node;
}

function deserializeImportDefaultSpecifier(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ImportDefaultSpecifier"),
      (node$0.local = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.local = deserializeBindingIdentifier(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeImportNamespaceSpecifier(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ImportNamespaceSpecifier"),
      (node$0.local = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.local = deserializeBindingIdentifier(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeWithClause(pos) {
  return { attributes: deserializeVecImportAttribute(pos + 16) };
}

function deserializeImportAttribute(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ImportAttribute"),
      (node$0.key = null),
      (node$0.value = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.key = deserializeImportAttributeKey(pos + 16);
  node.value = deserializeStringLiteral(pos + 72);
  parent = previousParent;
  return node;
}

function deserializeImportAttributeKey(pos) {
  switch (uint8[pos]) {
    case 0:
      return deserializeIdentifierName(pos + 8);
    case 1:
      return deserializeStringLiteral(pos + 8);
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for ImportAttributeKey`);
  }
}

function deserializeExportDeclaration(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ExportNamedDeclaration"),
      (node$0.declaration = null),
      (node$0.specifiers = []),
      (node$0.source = null),
      (node$0.exportKind = null),
      (node$0.attributes = []),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    declaration = deserializeDeclaration(pos + 16);
  node.declaration = declaration;
  node.exportKind =
    declaration.declare === true
    || declaration.type === "TSTypeAliasDeclaration"
    || declaration.type === "TSInterfaceDeclaration"
      ? "type"
      : "value";
  parent = previousParent;
  return node;
}

function deserializeExportNamedDeclaration(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ExportNamedDeclaration"),
      (node$0.declaration = null),
      (node$0.specifiers = null),
      (node$0.source = null),
      (node$0.exportKind = deserializeImportOrExportKind(pos + 12)),
      (node$0.attributes = []),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.specifiers = deserializeVecExportSpecifier(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeExportFromDeclaration(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ExportNamedDeclaration"),
      (node$0.declaration = null),
      (node$0.specifiers = null),
      (node$0.source = null),
      (node$0.exportKind = deserializeImportOrExportKind(pos + 12)),
      (node$0.attributes = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    withClause = deserializeOptionBoxWithClause(pos + 88);
  node.specifiers = deserializeVecExportSpecifier(pos + 16);
  node.source = deserializeStringLiteral(pos + 40);
  node.attributes = withClause === null ? [] : withClause.attributes;
  parent = previousParent;
  return node;
}

function deserializeExportDefaultDeclaration(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ExportDefaultDeclaration"),
      (node$0.declaration = null),
      (node$0.exportKind = "value"),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.declaration = deserializeExportDefaultDeclarationKind(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeExportAllDeclaration(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ExportAllDeclaration"),
      (node$0.exported = null),
      (node$0.source = null),
      (node$0.attributes = null),
      (node$0.exportKind = deserializeImportOrExportKind(pos + 12)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    withClause = deserializeOptionBoxWithClause(pos + 120);
  node.exported = deserializeOptionModuleExportName(pos + 16);
  node.source = deserializeStringLiteral(pos + 72);
  node.attributes = withClause === null ? [] : withClause.attributes;
  parent = previousParent;
  return node;
}

function deserializeExportSpecifier(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "ExportSpecifier"),
      (node$0.local = null),
      (node$0.exported = null),
      (node$0.exportKind = deserializeImportOrExportKind(pos + 12)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.local = deserializeModuleExportName(pos + 16);
  node.exported = deserializeModuleExportName(pos + 72);
  parent = previousParent;
  return node;
}

function deserializeExportDefaultDeclarationKind(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeBooleanLiteral(pos);
    case 1:
      return deserializeNullLiteral(pos);
    case 2:
      return deserializeNumericLiteral(pos);
    case 3:
      return deserializeBigIntLiteral(pos);
    case 4:
      return deserializeRegExpLiteral(pos);
    case 5:
      return deserializeStringLiteral(pos);
    case 6:
      return deserializeTemplateLiteral(pos);
    case 7:
      return deserializeIdentifierReference(pos);
    case 8:
      return deserializeSuper(pos);
    case 9:
      return deserializeArrayExpression(pos);
    case 10:
      return deserializeArrowFunctionExpression(pos);
    case 11:
      return deserializeAssignmentExpression(pos);
    case 12:
      return deserializeAwaitExpression(pos);
    case 13:
      return deserializeBinaryExpression(pos);
    case 14:
      return deserializeCallExpression(pos);
    case 15:
      return deserializeChainExpression(pos);
    case 16:
      return deserializeClass(pos);
    case 17:
      return deserializeConditionalExpression(pos);
    case 18:
      return deserializeFunction(pos);
    case 19:
      return deserializeImportExpression(pos);
    case 20:
      return deserializeLogicalExpression(pos);
    case 21:
      return deserializeNewExpression(pos);
    case 22:
      return deserializeObjectExpression(pos);
    case 23:
      return deserializeParenthesizedExpression(pos);
    case 24:
      return deserializeSequenceExpression(pos);
    case 25:
      return deserializeTaggedTemplateExpression(pos);
    case 26:
      return deserializeThisExpression(pos);
    case 27:
      return deserializeUnaryExpression(pos);
    case 28:
      return deserializeUpdateExpression(pos);
    case 29:
      return deserializeYieldExpression(pos);
    case 30:
      return deserializePrivateInExpression(pos);
    case 31:
      return deserializeImportMeta(pos);
    case 32:
      return deserializeNewTarget(pos);
    case 33:
      return deserializeJSXElement(pos);
    case 34:
      return deserializeJSXFragment(pos);
    case 35:
      return deserializeTSAsExpression(pos);
    case 36:
      return deserializeTSSatisfiesExpression(pos);
    case 37:
      return deserializeTSTypeAssertion(pos);
    case 38:
      return deserializeTSNonNullExpression(pos);
    case 39:
      return deserializeTSInstantiationExpression(pos);
    case 40:
      return deserializeV8IntrinsicExpression(pos);
    case 48:
      return deserializeComputedMemberExpression(pos);
    case 49:
      return deserializeStaticMemberExpression(pos);
    case 50:
      return deserializePrivateFieldExpression(pos);
    case 64:
      return deserializeFunction(pos);
    case 65:
      return deserializeClass(pos);
    case 66:
      return deserializeTSInterfaceDeclaration(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for ExportDefaultDeclarationKind`);
  }
}

function deserializeModuleExportName(pos) {
  switch (uint8[pos]) {
    case 0:
      return deserializeIdentifierName(pos + 8);
    case 1:
      return deserializeIdentifierReference(pos + 8);
    case 2:
      return deserializeStringLiteral(pos + 8);
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for ModuleExportName`);
  }
}

function deserializeV8IntrinsicExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "V8IntrinsicExpression"),
      (node$0.name = null),
      (node$0.arguments = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.name = deserializeIdentifierName(pos + 16);
  node.arguments = deserializeVecArgument(pos + 48);
  parent = previousParent;
  return node;
}

function deserializeBooleanLiteral(pos) {
  let node$0,
    value = uint8[pos + 12] === 1,
    start = int32[pos >> 2],
    end = int32[(pos >> 2) + 1],
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "Literal"),
      (node$0.value = value),
      (node$0.raw = null),
      (node$0.start = start),
      (node$0.end = end),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.raw = start === 0 && end === 0 ? null : value + "";
  parent = previousParent;
  return node;
}

function deserializeNullLiteral(pos) {
  let node$0,
    start = int32[pos >> 2],
    end = int32[(pos >> 2) + 1];
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "Literal"),
    (node$0.value = null),
    (node$0.raw = start === 0 && end === 0 ? null : "null"),
    (node$0.start = start),
    (node$0.end = end),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeNumericLiteral(pos) {
  let node$0,
    start = int32[pos >> 2],
    end = int32[(pos >> 2) + 1];
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "Literal"),
    (node$0.value = float64[(pos >> 3) + 4]),
    (node$0.raw =
      int32[(pos >> 2) + 4] === 0 && int32[(pos >> 2) + 5] === 0
        ? null
        : sourceText.slice(start, end)),
    (node$0.start = start),
    (node$0.end = end),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeStringLiteral(pos) {
  let node$0,
    start = int32[pos >> 2],
    end = int32[(pos >> 2) + 1],
    pos32 = pos >> 2,
    rawPtr = int32[pos32 + 8],
    hasRaw = rawPtr !== 0 || int32[pos32 + 9] !== 0;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "Literal"),
    (node$0.value =
      hasRaw
      && uint8[pos + 28] === 0
      && int32[pos32 + 4] === rawPtr + 1
      && int32[pos32 + 6] === int32[pos32 + 10] - 2
        ? sourceText.slice(start + 1, end - 1)
        : deserializeJSStr(pos + 16)),
    (node$0.raw = hasRaw ? sourceText.slice(start, end) : null),
    (node$0.start = start),
    (node$0.end = end),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeBigIntLiteral(pos) {
  let node$0,
    start = int32[pos >> 2],
    end = int32[(pos >> 2) + 1],
    bigint = deserializeStr(pos + 16);
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "Literal"),
    (node$0.value = BigInt(bigint)),
    (node$0.raw =
      int32[(pos >> 2) + 8] === 0 && int32[(pos >> 2) + 9] === 0
        ? null
        : sourceText.slice(start, end)),
    (node$0.bigint = bigint),
    (node$0.start = start),
    (node$0.end = end),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeRegExpLiteral(pos) {
  let node$0,
    start = int32[pos >> 2],
    end = int32[(pos >> 2) + 1],
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "Literal"),
      (node$0.value = null),
      (node$0.raw =
        int32[(pos >> 2) + 12] === 0 && int32[(pos >> 2) + 13] === 0
          ? null
          : sourceText.slice(start, end)),
      (node$0.regex = null),
      (node$0.start = start),
      (node$0.end = end),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    regex = deserializeRegExp(pos + 16),
    value = null;
  try {
    value = new RegExp(regex.pattern, regex.flags);
  } catch {}
  node.value = value;
  node.regex = regex;
  parent = previousParent;
  return node;
}

function deserializeRegExp(pos) {
  return {
    pattern: deserializeStr(pos),
    flags: deserializeRegExpFlags(pos + 24),
  };
}

function deserializeRegExpFlags(pos) {
  let flagBits = uint8[pos],
    flags = "";
  // Alphabetical order
  flagBits & 64 && (flags += "d");
  flagBits & 1 && (flags += "g");
  flagBits & 2 && (flags += "i");
  flagBits & 4 && (flags += "m");
  flagBits & 8 && (flags += "s");
  flagBits & 16 && (flags += "u");
  flagBits & 128 && (flags += "v");
  flagBits & 32 && (flags += "y");
  return flags;
}

function deserializeJSXElement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "JSXElement"),
      (node$0.openingElement = null),
      (node$0.children = null),
      (node$0.closingElement = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    closingElement = deserializeOptionBoxJSXClosingElement(pos + 48),
    openingElement = deserializeJSXOpeningElement(int32[(pos >> 2) + 4]);
  closingElement === null && (openingElement.selfClosing = true);
  node.openingElement = openingElement;
  node.children = deserializeVecJSXChild(pos + 24);
  node.closingElement = closingElement;
  parent = previousParent;
  return node;
}

function deserializeJSXOpeningElement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "JSXOpeningElement"),
      (node$0.name = null),
      (node$0.typeArguments = null),
      (node$0.attributes = null),
      (node$0.selfClosing = false),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.name = deserializeJSXElementName(pos + 16);
  node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
  node.attributes = deserializeVecJSXAttributeItem(pos + 40);
  parent = previousParent;
  return node;
}

function deserializeJSXClosingElement(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "JSXClosingElement"),
      (node$0.name = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.name = deserializeJSXElementName(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeJSXFragment(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "JSXFragment"),
      (node$0.openingFragment = null),
      (node$0.children = null),
      (node$0.closingFragment = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.openingFragment = deserializeJSXOpeningFragment(pos + 16);
  node.children = deserializeVecJSXChild(pos + 32);
  node.closingFragment = deserializeJSXClosingFragment(pos + 56);
  parent = previousParent;
  return node;
}

function deserializeJSXOpeningFragment(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "JSXOpeningFragment"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeJSXClosingFragment(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "JSXClosingFragment"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeJSXElementName(pos) {
  let node$0;
  switch (uint8[pos]) {
    case 0:
      return deserializeJSXIdentifier(int32[(pos >> 2) + 2]);
    case 1:
      let ident = deserializeIdentifierReference(int32[(pos >> 2) + 2]);
      return (
        (node$0 = Object.create(NodeProto)),
        (node$0.type = "JSXIdentifier"),
        (node$0.name = ident.name),
        (node$0.start = ident.start),
        (node$0.end = ident.end),
        (node$0.range = ident.range),
        (node$0.parent = parent),
        node$0
      );
    case 2:
      return deserializeJSXNamespacedName(int32[(pos >> 2) + 2]);
    case 3:
      return deserializeJSXMemberExpression(int32[(pos >> 2) + 2]);
    case 4:
      let thisExpr = deserializeThisExpression(int32[(pos >> 2) + 2]);
      return (
        (node$0 = Object.create(NodeProto)),
        (node$0.type = "JSXIdentifier"),
        (node$0.name = "this"),
        (node$0.start = thisExpr.start),
        (node$0.end = thisExpr.end),
        (node$0.range = thisExpr.range),
        (node$0.parent = parent),
        node$0
      );
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for JSXElementName`);
  }
}

function deserializeJSXNamespacedName(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "JSXNamespacedName"),
      (node$0.namespace = null),
      (node$0.name = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.namespace = deserializeJSXIdentifier(pos + 16);
  node.name = deserializeJSXIdentifier(pos + 48);
  parent = previousParent;
  return node;
}

function deserializeJSXMemberExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "JSXMemberExpression"),
      (node$0.object = null),
      (node$0.property = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.object = deserializeJSXMemberExpressionObject(pos + 16);
  node.property = deserializeJSXIdentifier(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeJSXMemberExpressionObject(pos) {
  let node$0;
  switch (uint8[pos]) {
    case 0:
      let ident = deserializeIdentifierReference(int32[(pos >> 2) + 2]);
      return (
        (node$0 = Object.create(NodeProto)),
        (node$0.type = "JSXIdentifier"),
        (node$0.name = ident.name),
        (node$0.start = ident.start),
        (node$0.end = ident.end),
        (node$0.range = ident.range),
        (node$0.parent = parent),
        node$0
      );
    case 1:
      return deserializeJSXMemberExpression(int32[(pos >> 2) + 2]);
    case 2:
      let thisExpr = deserializeThisExpression(int32[(pos >> 2) + 2]);
      return (
        (node$0 = Object.create(NodeProto)),
        (node$0.type = "JSXIdentifier"),
        (node$0.name = "this"),
        (node$0.start = thisExpr.start),
        (node$0.end = thisExpr.end),
        (node$0.range = thisExpr.range),
        (node$0.parent = parent),
        node$0
      );
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for JSXMemberExpressionObject`);
  }
}

function deserializeJSXExpressionContainer(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "JSXExpressionContainer"),
      (node$0.expression = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.expression = deserializeJSXExpression(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeJSXExpression(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeBooleanLiteral(pos);
    case 1:
      return deserializeNullLiteral(pos);
    case 2:
      return deserializeNumericLiteral(pos);
    case 3:
      return deserializeBigIntLiteral(pos);
    case 4:
      return deserializeRegExpLiteral(pos);
    case 5:
      return deserializeStringLiteral(pos);
    case 6:
      return deserializeTemplateLiteral(pos);
    case 7:
      return deserializeIdentifierReference(pos);
    case 8:
      return deserializeSuper(pos);
    case 9:
      return deserializeArrayExpression(pos);
    case 10:
      return deserializeArrowFunctionExpression(pos);
    case 11:
      return deserializeAssignmentExpression(pos);
    case 12:
      return deserializeAwaitExpression(pos);
    case 13:
      return deserializeBinaryExpression(pos);
    case 14:
      return deserializeCallExpression(pos);
    case 15:
      return deserializeChainExpression(pos);
    case 16:
      return deserializeClass(pos);
    case 17:
      return deserializeConditionalExpression(pos);
    case 18:
      return deserializeFunction(pos);
    case 19:
      return deserializeImportExpression(pos);
    case 20:
      return deserializeLogicalExpression(pos);
    case 21:
      return deserializeNewExpression(pos);
    case 22:
      return deserializeObjectExpression(pos);
    case 23:
      return deserializeParenthesizedExpression(pos);
    case 24:
      return deserializeSequenceExpression(pos);
    case 25:
      return deserializeTaggedTemplateExpression(pos);
    case 26:
      return deserializeThisExpression(pos);
    case 27:
      return deserializeUnaryExpression(pos);
    case 28:
      return deserializeUpdateExpression(pos);
    case 29:
      return deserializeYieldExpression(pos);
    case 30:
      return deserializePrivateInExpression(pos);
    case 31:
      return deserializeImportMeta(pos);
    case 32:
      return deserializeNewTarget(pos);
    case 33:
      return deserializeJSXElement(pos);
    case 34:
      return deserializeJSXFragment(pos);
    case 35:
      return deserializeTSAsExpression(pos);
    case 36:
      return deserializeTSSatisfiesExpression(pos);
    case 37:
      return deserializeTSTypeAssertion(pos);
    case 38:
      return deserializeTSNonNullExpression(pos);
    case 39:
      return deserializeTSInstantiationExpression(pos);
    case 40:
      return deserializeV8IntrinsicExpression(pos);
    case 48:
      return deserializeComputedMemberExpression(pos);
    case 49:
      return deserializeStaticMemberExpression(pos);
    case 50:
      return deserializePrivateFieldExpression(pos);
    case 64:
      return deserializeJSXEmptyExpression(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for JSXExpression`);
  }
}

function deserializeJSXEmptyExpression(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "JSXEmptyExpression"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeJSXAttributeItem(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeJSXAttribute(pos);
    case 1:
      return deserializeJSXSpreadAttribute(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for JSXAttributeItem`);
  }
}

function deserializeJSXAttribute(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "JSXAttribute"),
      (node$0.name = null),
      (node$0.value = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.name = deserializeJSXAttributeName(pos + 16);
  node.value = deserializeOptionJSXAttributeValue(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeJSXSpreadAttribute(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "JSXSpreadAttribute"),
      (node$0.argument = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.argument = deserializeExpression(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeJSXAttributeName(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeJSXIdentifier(pos);
    case 1:
      return deserializeJSXNamespacedName(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for JSXAttributeName`);
  }
}

function deserializeJSXAttributeValue(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeStringLiteral(pos);
    case 1:
      return deserializeJSXExpressionContainer(pos);
    case 2:
      return deserializeJSXElement(pos);
    case 3:
      return deserializeJSXFragment(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for JSXAttributeValue`);
  }
}

function deserializeJSXIdentifier(pos) {
  let node$0,
    start = int32[pos >> 2],
    end = int32[(pos >> 2) + 1];
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "JSXIdentifier"),
    (node$0.name =
      int32[(pos >> 2) + 4] >= sourceStartPos
        ? sourceText.slice(start, end)
        : deserializeStr(pos + 16)),
    (node$0.start = start),
    (node$0.end = end),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeJSXChild(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeJSXText(pos);
    case 1:
      return deserializeJSXElement(pos);
    case 2:
      return deserializeJSXFragment(pos);
    case 3:
      return deserializeJSXExpressionContainer(pos);
    case 4:
      return deserializeJSXSpreadChild(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for JSXChild`);
  }
}

function deserializeJSXSpreadChild(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "JSXSpreadChild"),
      (node$0.expression = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.expression = deserializeExpression(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeJSXText(pos) {
  let node$0,
    start = int32[pos >> 2],
    end = int32[(pos >> 2) + 1],
    pos32 = pos >> 2,
    rawPtr = int32[pos32 + 8],
    raw = rawPtr === 0 && int32[pos32 + 9] === 0 ? null : sourceText.slice(start, end);
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "JSXText"),
    (node$0.value =
      raw !== null && int32[pos32 + 4] === rawPtr && int32[pos32 + 6] === int32[pos32 + 10]
        ? raw
        : deserializeStr(pos + 16)),
    (node$0.raw = raw),
    (node$0.start = start),
    (node$0.end = end),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeTSThisParameter(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "Identifier"),
      (node$0.decorators = []),
      (node$0.name = "this"),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 24);
  parent = previousParent;
  return node;
}

function deserializeTSEnumDeclaration(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSEnumDeclaration"),
      (node$0.id = null),
      (node$0.body = null),
      (node$0.const = uint8[pos + 12] === 1),
      (node$0.declare = uint8[pos + 13] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.id = deserializeBindingIdentifier(pos + 16);
  node.body = deserializeTSEnumBody(pos + 48);
  parent = previousParent;
  return node;
}

function deserializeTSEnumBody(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSEnumBody"),
      (node$0.members = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.members = deserializeVecTSEnumMember(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSEnumMember(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSEnumMember"),
      (node$0.id = null),
      (node$0.initializer = null),
      (node$0.computed = uint8[pos + 16] > 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.id = deserializeTSEnumMemberName(pos + 16);
  node.initializer = deserializeOptionExpression(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeTSEnumMemberName(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeIdentifierName(pos);
    case 1:
    case 2:
      return deserializeStringLiteral(pos);
    case 3:
      return deserializeTemplateLiteral(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for TSEnumMemberName`);
  }
}

function deserializeTSTypeAnnotation(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSTypeAnnotation"),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.typeAnnotation = deserializeTSType(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSLiteralType(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSLiteralType"),
      (node$0.literal = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.literal = deserializeTSLiteral(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSLiteral(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeBooleanLiteral(pos);
    case 1:
      return deserializeNumericLiteral(pos);
    case 2:
      return deserializeBigIntLiteral(pos);
    case 3:
      return deserializeStringLiteral(pos);
    case 4:
      return deserializeTemplateLiteral(pos);
    case 5:
      return deserializeUnaryExpression(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for TSLiteral`);
  }
}

function deserializeTSType(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeTSAnyKeyword(pos);
    case 1:
      return deserializeTSBigIntKeyword(pos);
    case 2:
      return deserializeTSBooleanKeyword(pos);
    case 3:
      return deserializeTSIntrinsicKeyword(pos);
    case 4:
      return deserializeTSNeverKeyword(pos);
    case 5:
      return deserializeTSNullKeyword(pos);
    case 6:
      return deserializeTSNumberKeyword(pos);
    case 7:
      return deserializeTSObjectKeyword(pos);
    case 8:
      return deserializeTSStringKeyword(pos);
    case 9:
      return deserializeTSSymbolKeyword(pos);
    case 10:
      return deserializeTSThisType(pos);
    case 11:
      return deserializeTSUndefinedKeyword(pos);
    case 12:
      return deserializeTSUnknownKeyword(pos);
    case 13:
      return deserializeTSVoidKeyword(pos);
    case 14:
      return deserializeTSArrayType(pos);
    case 15:
      return deserializeTSConditionalType(pos);
    case 16:
      return deserializeTSConstructorType(pos);
    case 17:
      return deserializeTSFunctionType(pos);
    case 18:
      return deserializeTSImportType(pos);
    case 19:
      return deserializeTSIndexedAccessType(pos);
    case 20:
      return deserializeTSInferType(pos);
    case 21:
      return deserializeTSIntersectionType(pos);
    case 22:
      return deserializeTSLiteralType(pos);
    case 23:
      return deserializeTSMappedType(pos);
    case 24:
      return deserializeTSNamedTupleMember(pos);
    case 26:
      return deserializeTSTemplateLiteralType(pos);
    case 27:
      return deserializeTSTupleType(pos);
    case 28:
      return deserializeTSTypeLiteral(pos);
    case 29:
      return deserializeTSTypeOperator(pos);
    case 30:
      return deserializeTSTypePredicate(pos);
    case 31:
      return deserializeTSTypeQuery(pos);
    case 32:
      return deserializeTSTypeReference(pos);
    case 33:
      return deserializeTSUnionType(pos);
    case 34:
      return deserializeTSParenthesizedType(pos);
    case 35:
      return deserializeJSDocNullableType(pos);
    case 36:
      return deserializeJSDocNonNullableType(pos);
    case 37:
      return deserializeJSDocUnknownType(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for TSType`);
  }
}

function deserializeTSConditionalType(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSConditionalType"),
      (node$0.checkType = null),
      (node$0.extendsType = null),
      (node$0.trueType = null),
      (node$0.falseType = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.checkType = deserializeTSType(pos + 16);
  node.extendsType = deserializeTSType(pos + 32);
  node.trueType = deserializeTSType(pos + 48);
  node.falseType = deserializeTSType(pos + 64);
  parent = previousParent;
  return node;
}

function deserializeTSUnionType(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSUnionType"),
      (node$0.types = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.types = deserializeVecTSType(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSIntersectionType(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSIntersectionType"),
      (node$0.types = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.types = deserializeVecTSType(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSParenthesizedType(pos) {
  let node;
  node = deserializeTSType(pos + 16);
  return node;
}

function deserializeTSTypeOperator(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSTypeOperator"),
      (node$0.operator = deserializeTSTypeOperatorOperator(pos + 12)),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.typeAnnotation = deserializeTSType(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSTypeOperatorOperator(pos) {
  switch (uint8[pos]) {
    case 0:
      return "keyof";
    case 1:
      return "unique";
    case 2:
      return "readonly";
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for TSTypeOperatorOperator`);
  }
}

function deserializeTSArrayType(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSArrayType"),
      (node$0.elementType = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.elementType = deserializeTSType(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSIndexedAccessType(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSIndexedAccessType"),
      (node$0.objectType = null),
      (node$0.indexType = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.objectType = deserializeTSType(pos + 16);
  node.indexType = deserializeTSType(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeTSTupleType(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSTupleType"),
      (node$0.elementTypes = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.elementTypes = deserializeVecTSTupleElement(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSNamedTupleMember(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSNamedTupleMember"),
      (node$0.label = null),
      (node$0.elementType = null),
      (node$0.optional = uint8[pos + 12] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.label = deserializeIdentifierName(pos + 16);
  node.elementType = deserializeTSTupleElement(pos + 48);
  parent = previousParent;
  return node;
}

function deserializeTSOptionalType(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSOptionalType"),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.typeAnnotation = deserializeTSType(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSRestType(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSRestType"),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.typeAnnotation = deserializeTSType(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSTupleElement(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeTSAnyKeyword(pos);
    case 1:
      return deserializeTSBigIntKeyword(pos);
    case 2:
      return deserializeTSBooleanKeyword(pos);
    case 3:
      return deserializeTSIntrinsicKeyword(pos);
    case 4:
      return deserializeTSNeverKeyword(pos);
    case 5:
      return deserializeTSNullKeyword(pos);
    case 6:
      return deserializeTSNumberKeyword(pos);
    case 7:
      return deserializeTSObjectKeyword(pos);
    case 8:
      return deserializeTSStringKeyword(pos);
    case 9:
      return deserializeTSSymbolKeyword(pos);
    case 10:
      return deserializeTSThisType(pos);
    case 11:
      return deserializeTSUndefinedKeyword(pos);
    case 12:
      return deserializeTSUnknownKeyword(pos);
    case 13:
      return deserializeTSVoidKeyword(pos);
    case 14:
      return deserializeTSArrayType(pos);
    case 15:
      return deserializeTSConditionalType(pos);
    case 16:
      return deserializeTSConstructorType(pos);
    case 17:
      return deserializeTSFunctionType(pos);
    case 18:
      return deserializeTSImportType(pos);
    case 19:
      return deserializeTSIndexedAccessType(pos);
    case 20:
      return deserializeTSInferType(pos);
    case 21:
      return deserializeTSIntersectionType(pos);
    case 22:
      return deserializeTSLiteralType(pos);
    case 23:
      return deserializeTSMappedType(pos);
    case 24:
      return deserializeTSNamedTupleMember(pos);
    case 26:
      return deserializeTSTemplateLiteralType(pos);
    case 27:
      return deserializeTSTupleType(pos);
    case 28:
      return deserializeTSTypeLiteral(pos);
    case 29:
      return deserializeTSTypeOperator(pos);
    case 30:
      return deserializeTSTypePredicate(pos);
    case 31:
      return deserializeTSTypeQuery(pos);
    case 32:
      return deserializeTSTypeReference(pos);
    case 33:
      return deserializeTSUnionType(pos);
    case 34:
      return deserializeTSParenthesizedType(pos);
    case 35:
      return deserializeJSDocNullableType(pos);
    case 36:
      return deserializeJSDocNonNullableType(pos);
    case 37:
      return deserializeJSDocUnknownType(pos);
    case 64:
      return deserializeTSOptionalType(pos);
    case 65:
      return deserializeTSRestType(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for TSTupleElement`);
  }
}

function deserializeTSAnyKeyword(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "TSAnyKeyword"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeTSStringKeyword(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "TSStringKeyword"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeTSBooleanKeyword(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "TSBooleanKeyword"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeTSNumberKeyword(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "TSNumberKeyword"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeTSNeverKeyword(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "TSNeverKeyword"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeTSIntrinsicKeyword(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "TSIntrinsicKeyword"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeTSUnknownKeyword(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "TSUnknownKeyword"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeTSNullKeyword(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "TSNullKeyword"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeTSUndefinedKeyword(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "TSUndefinedKeyword"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeTSVoidKeyword(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "TSVoidKeyword"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeTSSymbolKeyword(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "TSSymbolKeyword"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeTSThisType(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "TSThisType"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeTSObjectKeyword(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "TSObjectKeyword"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeTSBigIntKeyword(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "TSBigIntKeyword"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeTSTypeReference(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSTypeReference"),
      (node$0.typeName = null),
      (node$0.typeArguments = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.typeName = deserializeTSTypeName(pos + 16);
  node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeTSTypeName(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeIdentifierReference(pos);
    case 1:
      return deserializeTSQualifiedName(pos);
    case 2:
      return deserializeThisExpression(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for TSTypeName`);
  }
}

function deserializeTSQualifiedName(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSQualifiedName"),
      (node$0.left = null),
      (node$0.right = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.left = deserializeTSTypeName(pos + 16);
  node.right = deserializeIdentifierName(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeTSTypeParameterInstantiation(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSTypeParameterInstantiation"),
      (node$0.params = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.params = deserializeVecTSType(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSTypeParameter(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSTypeParameter"),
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
      node$0));
  node.name = deserializeBindingIdentifier(pos + 16);
  node.constraint = deserializeOptionTSType(pos + 48);
  node.default = deserializeOptionTSType(pos + 64);
  parent = previousParent;
  return node;
}

function deserializeTSTypeParameterDeclaration(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSTypeParameterDeclaration"),
      (node$0.params = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.params = deserializeVecTSTypeParameter(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSTypeAliasDeclaration(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSTypeAliasDeclaration"),
      (node$0.id = null),
      (node$0.typeParameters = null),
      (node$0.typeAnnotation = null),
      (node$0.declare = uint8[pos + 72] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.id = deserializeBindingIdentifier(pos + 16);
  node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 48);
  node.typeAnnotation = deserializeTSType(pos + 56);
  parent = previousParent;
  return node;
}

function deserializeTSAccessibility(pos) {
  switch (uint8[pos]) {
    case 0:
      return "private";
    case 1:
      return "protected";
    case 2:
      return "public";
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for TSAccessibility`);
  }
}

function deserializeTSClassImplements(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSClassImplements"),
      (node$0.expression = null),
      (node$0.typeArguments = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    expression = deserializeTSTypeName(pos + 16);
  if (expression.type === "TSQualifiedName") {
    let object = expression.left,
      { right } = expression,
      start,
      end,
      previous = (expression =
        ((node$0 = Object.create(NodeProto)),
        (node$0.type = "MemberExpression"),
        (node$0.object = object),
        (node$0.property = right),
        (node$0.optional = false),
        (node$0.computed = false),
        (node$0.start = start = expression.start),
        (node$0.end = end = expression.end),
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
        ((node$0 = Object.create(NodeProto)),
        (node$0.type = "MemberExpression"),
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
  node.expression = expression;
  node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeTSInterfaceDeclaration(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSInterfaceDeclaration"),
      (node$0.id = null),
      (node$0.typeParameters = null),
      (node$0.extends = null),
      (node$0.body = null),
      (node$0.declare = uint8[pos + 88] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.id = deserializeBindingIdentifier(pos + 16);
  node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 48);
  node.extends = deserializeVecTSInterfaceHeritage(pos + 56);
  node.body = deserializeTSInterfaceBody(int32[(pos >> 2) + 20]);
  parent = previousParent;
  return node;
}

function deserializeTSInterfaceBody(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSInterfaceBody"),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.body = deserializeVecTSSignature(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSPropertySignature(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSPropertySignature"),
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
      node$0));
  node.key = deserializePropertyKey(pos + 16);
  node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeTSSignature(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeTSIndexSignature(pos);
    case 1:
      return deserializeTSPropertySignature(pos);
    case 2:
      return deserializeTSCallSignatureDeclaration(pos);
    case 3:
      return deserializeTSConstructSignatureDeclaration(pos);
    case 4:
      return deserializeTSMethodSignature(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for TSSignature`);
  }
}

function deserializeTSIndexSignature(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSIndexSignature"),
      (node$0.parameters = null),
      (node$0.typeAnnotation = null),
      (node$0.readonly = uint8[pos + 12] === 1),
      (node$0.static = uint8[pos + 13] === 1),
      (node$0.accessibility = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.parameters = [deserializeTSIndexSignatureName(pos + 16)];
  node.typeAnnotation = deserializeTSTypeAnnotation(int32[(pos >> 2) + 14]);
  parent = previousParent;
  return node;
}

function deserializeTSCallSignatureDeclaration(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSCallSignatureDeclaration"),
      (node$0.typeParameters = null),
      (node$0.params = null),
      (node$0.returnType = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    params = deserializeFormalParameters(int32[(pos >> 2) + 8]),
    thisParam = deserializeOptionBoxTSThisParameter(pos + 24);
  thisParam !== null && params.unshift(thisParam);
  node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
  node.params = params;
  node.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 40);
  parent = previousParent;
  return node;
}

function deserializeTSMethodSignatureKind(pos) {
  switch (uint8[pos]) {
    case 0:
      return "method";
    case 1:
      return "get";
    case 2:
      return "set";
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for TSMethodSignatureKind`);
  }
}

function deserializeTSMethodSignature(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSMethodSignature"),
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
      node$0)),
    params = deserializeFormalParameters(int32[(pos >> 2) + 12]),
    thisParam = deserializeOptionBoxTSThisParameter(pos + 40);
  thisParam !== null && params.unshift(thisParam);
  node.key = deserializePropertyKey(pos + 16);
  node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 32);
  node.params = params;
  node.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 56);
  parent = previousParent;
  return node;
}

function deserializeTSConstructSignatureDeclaration(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSConstructSignatureDeclaration"),
      (node$0.typeParameters = null),
      (node$0.params = null),
      (node$0.returnType = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
  node.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
  node.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeTSIndexSignatureName(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "Identifier"),
      (node$0.decorators = []),
      (node$0.name = deserializeStr(pos + 16)),
      (node$0.optional = false),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.typeAnnotation = deserializeTSTypeAnnotation(int32[(pos >> 2) + 8]);
  parent = previousParent;
  return node;
}

function deserializeTSInterfaceHeritage(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSInterfaceHeritage"),
      (node$0.expression = null),
      (node$0.typeArguments = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    expression = deserializeTSTypeName(pos + 16);
  if (expression.type === "TSQualifiedName") {
    let object = expression.left,
      { right } = expression,
      start,
      end,
      previous = (expression =
        ((node$0 = Object.create(NodeProto)),
        (node$0.type = "MemberExpression"),
        (node$0.object = object),
        (node$0.property = right),
        (node$0.optional = false),
        (node$0.computed = false),
        (node$0.start = start = expression.start),
        (node$0.end = end = expression.end),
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
        ((node$0 = Object.create(NodeProto)),
        (node$0.type = "MemberExpression"),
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
  node.expression = expression;
  node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeTSTypePredicate(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSTypePredicate"),
      (node$0.parameterName = null),
      (node$0.asserts = uint8[pos + 12] === 1),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.parameterName = deserializeTSTypePredicateName(pos + 16);
  node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeTSTypePredicateName(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeIdentifierName(pos);
    case 1:
      return deserializeTSThisType(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for TSTypePredicateName`);
  }
}

function deserializeTSExternalModuleDeclaration(pos) {
  let node$0,
    start = int32[pos >> 2],
    end = int32[(pos >> 2) + 1],
    declare = uint8[pos + 80] === 1,
    previousParent = parent,
    withClause = deserializeOptionBoxWithClause(pos + 64),
    body = deserializeOptionBoxTSModuleBlock(pos + 72),
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSModuleDeclaration"),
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
      node$0));
  node.id = deserializeStringLiteral(pos + 16);
  if (withClause !== null) for (let attribute of withClause.attributes) attribute.parent = node;
  body !== null && (body.parent = node);
  parent = previousParent;
  return node;
}

function deserializeTSNamespaceDeclaration(pos) {
  let node$0,
    kind = deserializeTSNamespaceDeclarationKind(pos + 64),
    start = int32[pos >> 2],
    end = int32[(pos >> 2) + 1],
    declare = uint8[pos + 65] === 1,
    previousParent = parent,
    body = deserializeTSNamespaceDeclarationBody(pos + 48),
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSModuleDeclaration"),
      (node$0.id = null),
      (node$0.body = body),
      (node$0.kind = kind),
      (node$0.declare = declare),
      (node$0.global = false),
      (node$0.start = start),
      (node$0.end = end),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    id = deserializeBindingIdentifier(pos + 16);
  if (body.type === "TSModuleBlock") {
    node.id = id;
    body.parent = node;
  } else {
    let innerId = body.id;
    if (innerId.type === "Identifier") {
      let start,
        end,
        outerId =
          (node.id =
          parent =
            ((node$0 = Object.create(NodeProto)),
            (node$0.type = "TSQualifiedName"),
            (node$0.left = id),
            (node$0.right = innerId),
            (node$0.start = start = id.start),
            (node$0.end = end = innerId.end),
            (node$0.range = [start, end]),
            (node$0.parent = node),
            node$0));
      id.parent = innerId.parent = outerId;
    } else {
      // Replace `left` of innermost `TSQualifiedName` with a nested `TSQualifiedName` with
      // `id` of this namespace on left, and previous `left` on right.
      node.id = innerId;
      innerId.parent = node;
      let { start } = id;
      for (;;) {
        innerId.start = innerId.range[0] = start;
        if (innerId.left.type === "Identifier") break;
        innerId = innerId.left;
      }
      let end,
        right = innerId.left;
      id.parent =
        right.parent =
        innerId.left =
          ((node$0 = Object.create(NodeProto)),
          (node$0.type = "TSQualifiedName"),
          (node$0.left = id),
          (node$0.right = right),
          (node$0.start = start),
          (node$0.end = end = right.end),
          (node$0.range = [start, end]),
          (node$0.parent = innerId),
          node$0);
    }
    body = body.body;
    node.body = body;
    body.parent = node;
  }
  parent = previousParent;
  return node;
}

function deserializeTSNamespaceDeclarationKind(pos) {
  switch (uint8[pos]) {
    case 0:
      return "module";
    case 1:
      return "namespace";
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for TSNamespaceDeclarationKind`);
  }
}

function deserializeTSNamespaceDeclarationBody(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeTSNamespaceDeclaration(pos);
    case 1:
      return deserializeTSModuleBlock(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for TSNamespaceDeclarationBody`);
  }
}

function deserializeTSGlobalDeclaration(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSModuleDeclaration"),
      (node$0.id = null),
      (node$0.body = null),
      (node$0.kind = "global"),
      (node$0.declare = uint8[pos + 88] === 1),
      (node$0.global = true),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    keywordStart,
    keywordEnd;
  node.id =
    ((node$0 = Object.create(NodeProto)),
    (node$0.type = "Identifier"),
    (node$0.decorators = []),
    (node$0.name = "global"),
    (node$0.optional = false),
    (node$0.typeAnnotation = null),
    (node$0.start = keywordStart = int32[(pos >> 2) + 4]),
    (node$0.end = keywordEnd = int32[(pos >> 2) + 5]),
    (node$0.range = [keywordStart, keywordEnd]),
    (node$0.parent = parent),
    node$0);
  node.body = deserializeTSModuleBlock(pos + 24);
  parent = previousParent;
  return node;
}

function deserializeTSModuleBlock(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSModuleBlock"),
      (node$0.body = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.body =
    int32[(pos >> 2) + 6] === 0
      ? deserializeVecStatement(pos + 40)
      : deserializeVecStatement(pos + 40, deserializeVecDirective(pos + 16));
  parent = previousParent;
  return node;
}

function deserializeTSTypeLiteral(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSTypeLiteral"),
      (node$0.members = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.members = deserializeVecTSSignature(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSInferType(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSInferType"),
      (node$0.typeParameter = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.typeParameter = deserializeTSTypeParameter(int32[(pos >> 2) + 4]);
  parent = previousParent;
  return node;
}

function deserializeTSTypeQuery(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSTypeQuery"),
      (node$0.exprName = null),
      (node$0.typeArguments = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.exprName = deserializeTSTypeQueryExprName(pos + 16);
  node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeTSTypeQueryExprName(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeIdentifierReference(pos);
    case 1:
      return deserializeTSQualifiedName(pos);
    case 2:
      return deserializeThisExpression(pos);
    case 3:
      return deserializeTSImportType(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for TSTypeQueryExprName`);
  }
}

function deserializeTSImportType(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSImportType"),
      (node$0.source = null),
      (node$0.options = null),
      (node$0.qualifier = null),
      (node$0.typeArguments = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.source = deserializeStringLiteral(pos + 16);
  node.options = deserializeOptionBoxObjectExpression(pos + 64);
  node.qualifier = deserializeOptionTSImportTypeQualifier(pos + 72);
  node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 88);
  parent = previousParent;
  return node;
}

function deserializeTSImportTypeQualifier(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeIdentifierName(pos);
    case 1:
      return deserializeTSImportTypeQualifiedName(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for TSImportTypeQualifier`);
  }
}

function deserializeTSImportTypeQualifiedName(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSQualifiedName"),
      (node$0.left = null),
      (node$0.right = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.left = deserializeTSImportTypeQualifier(pos + 16);
  node.right = deserializeIdentifierName(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeTSFunctionType(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSFunctionType"),
      (node$0.typeParameters = null),
      (node$0.params = null),
      (node$0.returnType = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0)),
    params = deserializeFormalParameters(int32[(pos >> 2) + 8]),
    thisParam = deserializeOptionBoxTSThisParameter(pos + 24);
  thisParam !== null && params.unshift(thisParam);
  node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
  node.params = params;
  node.returnType = deserializeTSTypeAnnotation(int32[(pos >> 2) + 10]);
  parent = previousParent;
  return node;
}

function deserializeTSConstructorType(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSConstructorType"),
      (node$0.abstract = uint8[pos + 40] === 1),
      (node$0.typeParameters = null),
      (node$0.params = null),
      (node$0.returnType = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
  node.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
  node.returnType = deserializeTSTypeAnnotation(int32[(pos >> 2) + 8]);
  parent = previousParent;
  return node;
}

function deserializeTSMappedType(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSMappedType"),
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
      node$0)),
    optional = deserializeOptionTSMappedTypeModifierOperator(pos + 96);
  optional === null && (optional = false);
  node.key = deserializeBindingIdentifier(pos + 16);
  node.constraint = deserializeTSType(pos + 48);
  node.nameType = deserializeOptionTSType(pos + 64);
  node.typeAnnotation = deserializeOptionTSType(pos + 80);
  node.optional = optional;
  parent = previousParent;
  return node;
}

function deserializeTSMappedTypeModifierOperator(pos) {
  switch (uint8[pos]) {
    case 0:
      return true;
    case 1:
      return "+";
    case 2:
      return "-";
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for TSMappedTypeModifierOperator`);
  }
}

function deserializeTSTemplateLiteralType(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSTemplateLiteralType"),
      (node$0.quasis = null),
      (node$0.types = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.quasis = deserializeVecTemplateElement(pos + 16);
  node.types = deserializeVecTSType(pos + 40);
  parent = previousParent;
  return node;
}

function deserializeTSAsExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSAsExpression"),
      (node$0.expression = null),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.expression = deserializeExpression(pos + 16);
  node.typeAnnotation = deserializeTSType(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeTSSatisfiesExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSSatisfiesExpression"),
      (node$0.expression = null),
      (node$0.typeAnnotation = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.expression = deserializeExpression(pos + 16);
  node.typeAnnotation = deserializeTSType(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeTSTypeAssertion(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSTypeAssertion"),
      (node$0.typeAnnotation = null),
      (node$0.expression = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.typeAnnotation = deserializeTSType(pos + 16);
  node.expression = deserializeExpression(pos + 32);
  parent = previousParent;
  return node;
}

function deserializeTSImportEqualsDeclaration(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSImportEqualsDeclaration"),
      (node$0.id = null),
      (node$0.moduleReference = null),
      (node$0.importKind = deserializeImportOrExportKind(pos + 12)),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.id = deserializeBindingIdentifier(pos + 16);
  node.moduleReference = deserializeTSModuleReference(pos + 48);
  parent = previousParent;
  return node;
}

function deserializeTSModuleReference(pos) {
  let tag = uint8[pos];
  pos = int32[(pos >> 2) + 2];
  switch (tag) {
    case 0:
      return deserializeTSExternalModuleReference(pos);
    case 1:
      return deserializeIdentifierReference(pos);
    case 2:
      return deserializeTSQualifiedName(pos);
    default:
      throw Error(`Unexpected discriminant ${tag} for TSModuleReference`);
  }
}

function deserializeTSExternalModuleReference(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSExternalModuleReference"),
      (node$0.expression = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.expression = deserializeStringLiteral(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSNonNullExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSNonNullExpression"),
      (node$0.expression = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.expression = deserializeExpression(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeDecorator(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "Decorator"),
      (node$0.expression = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.expression = deserializeExpression(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSExportAssignment(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSExportAssignment"),
      (node$0.expression = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.expression = deserializeExpression(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSNamespaceExportDeclaration(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSNamespaceExportDeclaration"),
      (node$0.id = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.id = deserializeIdentifierName(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeTSInstantiationExpression(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSInstantiationExpression"),
      (node$0.expression = null),
      (node$0.typeArguments = null),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.expression = deserializeExpression(pos + 16);
  node.typeArguments = deserializeTSTypeParameterInstantiation(int32[(pos >> 2) + 8]);
  parent = previousParent;
  return node;
}

function deserializeImportOrExportKind(pos) {
  switch (uint8[pos]) {
    case 0:
      return "value";
    case 1:
      return "type";
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for ImportOrExportKind`);
  }
}

function deserializeJSDocNullableType(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSJSDocNullableType"),
      (node$0.typeAnnotation = null),
      (node$0.postfix = uint8[pos + 12] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.typeAnnotation = deserializeTSType(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeJSDocNonNullableType(pos) {
  let node$0,
    start,
    end,
    previousParent = parent,
    node = (parent =
      ((node$0 = Object.create(NodeProto)),
      (node$0.type = "TSJSDocNonNullableType"),
      (node$0.typeAnnotation = null),
      (node$0.postfix = uint8[pos + 12] === 1),
      (node$0.start = start = int32[pos >> 2]),
      (node$0.end = end = int32[(pos >> 2) + 1]),
      (node$0.range = [start, end]),
      (node$0.parent = parent),
      node$0));
  node.typeAnnotation = deserializeTSType(pos + 16);
  parent = previousParent;
  return node;
}

function deserializeJSDocUnknownType(pos) {
  let node$0, start, end;
  return (
    (node$0 = Object.create(NodeProto)),
    (node$0.type = "TSJSDocUnknownType"),
    (node$0.start = start = int32[pos >> 2]),
    (node$0.end = end = int32[(pos >> 2) + 1]),
    (node$0.range = [start, end]),
    (node$0.parent = parent),
    node$0
  );
}

function deserializeModuleKind(pos) {
  switch (uint8[pos]) {
    case 0:
      return "script";
    case 1:
      return "module";
    case 3:
      return "commonjs";
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for ModuleKind`);
  }
}

function deserializeAssignmentOperator(pos) {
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
      throw Error(`Unexpected discriminant ${uint8[pos]} for AssignmentOperator`);
  }
}

function deserializeBinaryOperator(pos) {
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
      throw Error(`Unexpected discriminant ${uint8[pos]} for BinaryOperator`);
  }
}

function deserializeLogicalOperator(pos) {
  switch (uint8[pos]) {
    case 0:
      return "||";
    case 1:
      return "&&";
    case 2:
      return "??";
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for LogicalOperator`);
  }
}

function deserializeUnaryOperator(pos) {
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
      throw Error(`Unexpected discriminant ${uint8[pos]} for UnaryOperator`);
  }
}

function deserializeUpdateOperator(pos) {
  switch (uint8[pos]) {
    case 0:
      return "++";
    case 1:
      return "--";
    default:
      throw Error(`Unexpected discriminant ${uint8[pos]} for UpdateOperator`);
  }
}

function deserializeStr(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return "";
  pos = int32[pos32];
  let end = pos + len,
    isInSourceRegion = pos >= sourceStartPos;
  if (isInSourceRegion && end <= firstNonAsciiPos)
    return sourceTextLatin.substr(pos - sourceStartPos, len);
  // Use `utf8Slice` for strings longer than 64 bytes
  if (len > 64) return utf8Slice.call(uint8, pos, end);
  // If string is in source region, use slice of `sourceTextLatin` if all ASCII
  if (isInSourceRegion) {
    // Check if all bytes are ASCII, use `utf8Slice` if not
    for (let i = pos; i < end; i++) if (uint8[i] >= 128) return utf8Slice.call(uint8, pos, end);
    // String is all ASCII, so slice from `sourceTextLatin`
    return sourceTextLatin.substr(pos - sourceStartPos, len);
  }
  // String is not in source region - use `fromCharCode.apply` with a temp array of correct length.
  // Copy bytes into temp array.
  // If any byte is non-ASCII, use `utf8Slice`.
  let arr = stringDecodeArrays[len];
  for (let i = 0; i < len; i++) {
    let b = uint8[pos + i];
    if (b >= 128) return utf8Slice.call(uint8, pos, end);
    arr[i] = b;
  }
  // Call `fromCharCode` with temp array
  return fromCharCode.apply(null, arr);
}

function deserializeVecDirective(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeDirective(pos);
    pos += 80;
  }
  return arr;
}

function deserializeVecStatement(pos, arr) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return arr === void 0 ? [] : arr;
  pos = int32[pos32];
  let i = 0;
  if (arr === void 0 || arr.length === 0) arr = Array(len);
  else {
    i = arr.length;
    arr.length = i + len;
  }
  let end = i + len;
  for (; i < end; i++) {
    arr[i] = deserializeStatement(pos);
    pos += 16;
  }
  return arr;
}

function deserializeVecArrayExpressionElement(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeArrayExpressionElement(pos);
    pos += 16;
  }
  return arr;
}

function deserializeVecObjectPropertyKind(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeObjectPropertyKind(pos);
    pos += 16;
  }
  return arr;
}

function deserializeVecTemplateElement(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeTemplateElement(pos);
    pos += 48;
  }
  return arr;
}

function deserializeVecExpression(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeExpression(pos);
    pos += 16;
  }
  return arr;
}

function deserializeOptionBoxTSTypeParameterInstantiation(pos) {
  return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
    ? null
    : deserializeTSTypeParameterInstantiation(int32[pos >> 2]);
}

function deserializeJSStr(pos) {
  if (uint8[pos + 12] === 0) return deserializeStr(pos);
  let buffer = uint8,
    pos32 = pos >> 2,
    len = int32[pos32 + 2];
  pos = int32[pos32];
  let end = pos + len,
    out = "";
  for (; pos < end;) {
    let first = buffer[pos++],
      codePoint;
    codePoint =
      first < 128
        ? first
        : first < 224
          ? ((first & 31) << 6) | (buffer[pos++] & 63)
          : first < 240
            ? ((first & 15) << 12) | ((buffer[pos++] & 63) << 6) | (buffer[pos++] & 63)
            : ((first & 7) << 18)
              | ((buffer[pos++] & 63) << 12)
              | ((buffer[pos++] & 63) << 6)
              | (buffer[pos++] & 63);
    // Unlike UTF-8 decoders, `fromCodePoint` preserves surrogate code points
    out += String.fromCodePoint(codePoint);
  }
  return out;
}

function deserializeOptionJSStr(pos) {
  return uint8[pos + 12] === 2 ? null : deserializeJSStr(pos);
}

function deserializeVecArgument(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeArgument(pos);
    pos += 16;
  }
  return arr;
}

function deserializeVecArrayAssignmentTargetElement(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeArrayAssignmentTargetElement(pos);
    pos += 16;
  }
  return arr;
}

function deserializeOptionBoxAssignmentTargetRest(pos) {
  return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
    ? null
    : deserializeAssignmentTargetRest(int32[pos >> 2]);
}

function deserializeVecAssignmentTargetProperty(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeAssignmentTargetProperty(pos);
    pos += 16;
  }
  return arr;
}

function deserializeOptionExpression(pos) {
  return uint8[pos] === 255 ? null : deserializeExpression(pos);
}

function deserializeVecVariableDeclarator(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeVariableDeclarator(pos);
    pos += 56;
  }
  return arr;
}

function deserializeOptionBoxTSTypeAnnotation(pos) {
  return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
    ? null
    : deserializeTSTypeAnnotation(int32[pos >> 2]);
}

function deserializeOptionStatement(pos) {
  return uint8[pos] === 255 ? null : deserializeStatement(pos);
}

function deserializeOptionForStatementInit(pos) {
  return uint8[pos] === 255 ? null : deserializeForStatementInit(pos);
}

function deserializeOptionLabelIdentifier(pos) {
  return int32[(pos >> 2) + 4] === 0 && int32[(pos >> 2) + 5] === 0
    ? null
    : deserializeLabelIdentifier(pos);
}

function deserializeVecSwitchCase(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeSwitchCase(pos);
    pos += 56;
  }
  return arr;
}

function deserializeOptionBoxCatchClause(pos) {
  return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
    ? null
    : deserializeCatchClause(int32[pos >> 2]);
}

function deserializeOptionBoxBlockStatement(pos) {
  return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
    ? null
    : deserializeBlockStatement(int32[pos >> 2]);
}

function deserializeOptionCatchParameter(pos) {
  return uint8[pos + 16] === 255 ? null : deserializeCatchParameter(pos);
}

function deserializeVecBindingProperty(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeBindingProperty(pos);
    pos += 48;
  }
  return arr;
}

function deserializeOptionBoxBindingRestElement(pos) {
  return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
    ? null
    : deserializeBindingRestElement(int32[pos >> 2]);
}

function deserializeVecArrayPatternElement(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeArrayPatternElement(pos);
    pos += 16;
  }
  return arr;
}

function deserializeOptionBindingIdentifier(pos) {
  return int32[(pos >> 2) + 4] === 0 && int32[(pos >> 2) + 5] === 0
    ? null
    : deserializeBindingIdentifier(pos);
}

function deserializeOptionBoxTSTypeParameterDeclaration(pos) {
  return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
    ? null
    : deserializeTSTypeParameterDeclaration(int32[pos >> 2]);
}

function deserializeOptionBoxTSThisParameter(pos) {
  return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
    ? null
    : deserializeTSThisParameter(int32[pos >> 2]);
}

function deserializeOptionBoxFunctionBody(pos) {
  return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
    ? null
    : deserializeFunctionBody(int32[pos >> 2]);
}

function deserializeVecFormalParameter(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeFormalParameter(pos);
    pos += 72;
  }
  return arr;
}

function deserializeVecDecorator(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeDecorator(pos);
    pos += 32;
  }
  return arr;
}

function deserializeOptionBoxExpression(pos) {
  return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
    ? null
    : deserializeExpression(int32[pos >> 2]);
}

function deserializeOptionTSAccessibility(pos) {
  return uint8[pos] === 255 ? null : deserializeTSAccessibility(pos);
}

function deserializeVecTSClassImplements(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeTSClassImplements(pos);
    pos += 40;
  }
  return arr;
}

function deserializeVecClassElement(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeClassElement(pos);
    pos += 16;
  }
  return arr;
}

function deserializeOptionImportPhase(pos) {
  return uint8[pos] === 2 ? null : deserializeImportPhase(pos);
}

function deserializeVecImportDeclarationSpecifier(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeImportDeclarationSpecifier(pos);
    pos += 16;
  }
  return arr;
}

function deserializeOptionVecImportDeclarationSpecifier(pos) {
  return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
    ? null
    : deserializeVecImportDeclarationSpecifier(pos);
}

function deserializeOptionBoxWithClause(pos) {
  return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
    ? null
    : deserializeWithClause(int32[pos >> 2]);
}

function deserializeVecImportAttribute(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeImportAttribute(pos);
    pos += 120;
  }
  return arr;
}

function deserializeVecExportSpecifier(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeExportSpecifier(pos);
    pos += 128;
  }
  return arr;
}

function deserializeOptionModuleExportName(pos) {
  return uint8[pos] === 255 ? null : deserializeModuleExportName(pos);
}

function deserializeVecJSXChild(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeJSXChild(pos);
    pos += 16;
  }
  return arr;
}

function deserializeOptionBoxJSXClosingElement(pos) {
  return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
    ? null
    : deserializeJSXClosingElement(int32[pos >> 2]);
}

function deserializeVecJSXAttributeItem(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeJSXAttributeItem(pos);
    pos += 16;
  }
  return arr;
}

function deserializeOptionJSXAttributeValue(pos) {
  return uint8[pos] === 255 ? null : deserializeJSXAttributeValue(pos);
}

function deserializeVecTSEnumMember(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeTSEnumMember(pos);
    pos += 48;
  }
  return arr;
}

function deserializeVecTSType(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeTSType(pos);
    pos += 16;
  }
  return arr;
}

function deserializeVecTSTupleElement(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeTSTupleElement(pos);
    pos += 16;
  }
  return arr;
}

function deserializeOptionTSType(pos) {
  return uint8[pos] === 255 ? null : deserializeTSType(pos);
}

function deserializeVecTSTypeParameter(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeTSTypeParameter(pos);
    pos += 80;
  }
  return arr;
}

function deserializeVecTSInterfaceHeritage(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeTSInterfaceHeritage(pos);
    pos += 40;
  }
  return arr;
}

function deserializeVecTSSignature(pos) {
  let pos32 = pos >> 2,
    len = int32[pos32 + 2];
  if (len === 0) return [];
  pos = int32[pos32];
  let arr = Array(len);
  for (let i = 0; i < len; i++) {
    arr[i] = deserializeTSSignature(pos);
    pos += 16;
  }
  return arr;
}

function deserializeOptionBoxTSModuleBlock(pos) {
  return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
    ? null
    : deserializeTSModuleBlock(int32[pos >> 2]);
}

function deserializeOptionBoxObjectExpression(pos) {
  return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
    ? null
    : deserializeObjectExpression(int32[pos >> 2]);
}

function deserializeOptionTSImportTypeQualifier(pos) {
  return uint8[pos] === 2 ? null : deserializeTSImportTypeQualifier(pos);
}

function deserializeOptionTSMappedTypeModifierOperator(pos) {
  return uint8[pos] === 255 ? null : deserializeTSMappedTypeModifierOperator(pos);
}
