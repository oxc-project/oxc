// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/raw_transfer.rs`.

let sourceText,
  sourceTextLatin,
  sourceStartPos = 0,
  firstNonAsciiPos = 0,
  lastNonAsciiCharEndPos = 0;

const { fromCharCode } = String,
  { utf8Slice, latin1Slice } = Buffer.prototype,
  stringDecodeArrays = Array(65).fill(null);
for (let i = 0; i <= 64; i++) stringDecodeArrays[i] = Array(i).fill(0);

// Cache per-buffer deserializer closures so `uint8`, `int32`, and `float64` are
// immutable context slots per buffer rather than mutable module bindings reassigned on
// every parse. This lets V8 constant-fold their backing stores and avoid repeated
// mutable context-slot loads across AST reads.
// Keyed by `WeakMap` so cached closures are collected automatically when a buffer is evicted.
const deserializers = /* @__PURE__ */ new WeakMap();

export function deserialize(buffer, sourceText, sourceStartPos, sourceByteLen) {
  let deserializeBuffer = deserializers.get(buffer);
  if (deserializeBuffer === void 0) {
    deserializeBuffer = createDeserializer(buffer, buffer.int32, buffer.float64);
    deserializers.set(buffer, deserializeBuffer);
  }
  return deserializeBuffer(sourceText, sourceStartPos, sourceByteLen);
}

export function resetBuffer() {
  // Clear source text strings to allow them to be garbage collected
  sourceText = sourceTextLatin = void 0;
}

function createDeserializer(uint8, int32, float64) {
  function deserializeProgram(pos) {
    var _19, _0;
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      program = {
        type: "Program",
        body: null,
        sourceType: deserializeModuleKind(pos + 137),
        hashbang: null,
        start,
        end,
      };
    program.hashbang =
      ((_0 = pos + 56),
      int32[(_0 >> 2) + 4] === 0 && int32[(_0 >> 2) + 5] === 0
        ? null
        : ((_19 = _0),
          {
            type: "Hashbang",
            value: deserializeStr(_19 + 16),
            start: int32[_19 >> 2],
            end: int32[(_19 >> 2) + 1],
          }));
    let body = deserializeVecDirective(pos + 88);
    program.body = deserializeVecStatement(pos + 112, body);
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
    return {
      type: "Identifier",
      decorators: [],
      name: deserializeStr(pos + 16),
      optional: false,
      typeAnnotation: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeIdentifierReference(pos) {
    return {
      type: "Identifier",
      decorators: [],
      name: deserializeStr(pos + 16),
      optional: false,
      typeAnnotation: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeBindingIdentifier(pos) {
    return {
      type: "Identifier",
      decorators: [],
      name: deserializeStr(pos + 16),
      optional: false,
      typeAnnotation: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeLabelIdentifier(pos) {
    return {
      type: "Identifier",
      decorators: [],
      name: deserializeStr(pos + 16),
      optional: false,
      typeAnnotation: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeThisExpression(pos) {
    return {
      type: "ThisExpression",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeArrayExpression(pos) {
    let node = {
      type: "ArrayExpression",
      elements: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.elements = deserializeVecArrayExpressionElement(pos + 16);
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
    let node = {
      type: "ObjectExpression",
      properties: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.properties = deserializeVecObjectPropertyKind(pos + 16);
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
    let node = {
      type: "Property",
      kind: "init",
      key: null,
      value: null,
      method: false,
      shorthand: uint8[pos + 12] === 1,
      computed: uint8[pos + 16] < 64,
      optional: false,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.key = deserializePropertyKey(pos + 16);
    node.value = deserializeExpression(pos + 32);
    return node;
  }
  function deserializeObjectMethodProperty(pos) {
    let node = {
      type: "Property",
      kind: deserializeObjectMethodKind(pos + 12),
      key: null,
      value: null,
      method: uint8[pos + 12] === 0,
      shorthand: false,
      computed: uint8[pos + 16] < 64,
      optional: false,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.key = deserializePropertyKey(pos + 16);
    node.value = deserializeFunction(int32[(pos >> 2) + 8]);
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
    let node = {
      type: "TemplateLiteral",
      quasis: null,
      expressions: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.quasis = deserializeVecTemplateElement(pos + 16);
    node.expressions = deserializeVecExpression(pos + 40);
    return node;
  }
  function deserializeTaggedTemplateExpression(pos) {
    let node = {
      type: "TaggedTemplateExpression",
      tag: null,
      typeArguments: null,
      quasi: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.tag = deserializeExpression(pos + 16);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    node.quasi = deserializeTemplateLiteral(pos + 40);
    return node;
  }
  function deserializeTemplateElement(pos) {
    var _20, _1;
    let tail = uint8[pos + 12] === 1,
      start = int32[pos >> 2] - 1,
      end = int32[(pos >> 2) + 1] + 2 - tail;
    return {
      type: "TemplateElement",
      value:
        ((_1 = pos + 16),
        {
          raw: deserializeStr(_1),
          cooked: ((_20 = _1 + 16), uint8[_20 + 12] === 2 ? null : deserializeJSStr(_20)),
        }),
      tail,
      start,
      end,
    };
  }
  function deserializeComputedMemberExpression(pos) {
    let node = {
      type: "MemberExpression",
      object: null,
      property: null,
      optional: uint8[pos + 12] === 1,
      computed: true,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.object = deserializeExpression(pos + 16);
    node.property = deserializeExpression(pos + 32);
    return node;
  }
  function deserializeStaticMemberExpression(pos) {
    let node = {
      type: "MemberExpression",
      object: null,
      property: null,
      optional: uint8[pos + 12] === 1,
      computed: false,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.object = deserializeExpression(pos + 16);
    node.property = deserializeIdentifierName(pos + 32);
    return node;
  }
  function deserializePrivateFieldExpression(pos) {
    let node = {
      type: "MemberExpression",
      object: null,
      property: null,
      optional: uint8[pos + 12] === 1,
      computed: false,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.object = deserializeExpression(pos + 16);
    node.property = deserializePrivateIdentifier(pos + 32);
    return node;
  }
  function deserializeCallExpression(pos) {
    let node = {
      type: "CallExpression",
      callee: null,
      typeArguments: null,
      arguments: null,
      optional: uint8[pos + 12] === 1,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.callee = deserializeExpression(pos + 16);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    node.arguments = deserializeVecArgument(pos + 40);
    return node;
  }
  function deserializeNewExpression(pos) {
    let node = {
      type: "NewExpression",
      callee: null,
      typeArguments: null,
      arguments: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.callee = deserializeExpression(pos + 16);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    node.arguments = deserializeVecArgument(pos + 40);
    return node;
  }
  function deserializeImportMeta(pos) {
    let node = {
        type: "MetaProperty",
        meta: null,
        property: null,
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      importStart = int32[pos >> 2],
      importIdent = {
        type: "Identifier",
        decorators: [],
        name: "import",
        optional: false,
        typeAnnotation: null,
        start: importStart,
        end: int32[(pos >> 2) + 1] === 0 ? 0 : importStart + 6,
      },
      metaEnd = int32[(pos >> 2) + 1],
      metaIdent = {
        type: "Identifier",
        decorators: [],
        name: "meta",
        optional: false,
        typeAnnotation: null,
        start: metaEnd === 0 ? 0 : metaEnd - 4,
        end: metaEnd,
      };
    node.meta = importIdent;
    node.property = metaIdent;
    return node;
  }
  function deserializeNewTarget(pos) {
    let node = {
        type: "MetaProperty",
        meta: null,
        property: null,
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      newStart = int32[pos >> 2],
      newIdent = {
        type: "Identifier",
        decorators: [],
        name: "new",
        optional: false,
        typeAnnotation: null,
        start: newStart,
        end: int32[(pos >> 2) + 1] === 0 ? 0 : newStart + 3,
      },
      targetEnd = int32[(pos >> 2) + 1],
      targetIdent = {
        type: "Identifier",
        decorators: [],
        name: "target",
        optional: false,
        typeAnnotation: null,
        start: targetEnd === 0 ? 0 : targetEnd - 6,
        end: targetEnd,
      };
    node.meta = newIdent;
    node.property = targetIdent;
    return node;
  }
  function deserializeSpreadElement(pos) {
    let node = {
      type: "SpreadElement",
      argument: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.argument = deserializeExpression(pos + 16);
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
    let node = {
      type: "UpdateExpression",
      operator: deserializeUpdateOperator(pos + 12),
      prefix: uint8[pos + 13] === 1,
      argument: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.argument = deserializeSimpleAssignmentTarget(pos + 16);
    return node;
  }
  function deserializeUnaryExpression(pos) {
    let node = {
      type: "UnaryExpression",
      operator: deserializeUnaryOperator(pos + 12),
      argument: null,
      prefix: true,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.argument = deserializeExpression(pos + 16);
    return node;
  }
  function deserializeBinaryExpression(pos) {
    let node = {
      type: "BinaryExpression",
      left: null,
      operator: deserializeBinaryOperator(pos + 12),
      right: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.left = deserializeExpression(pos + 16);
    node.right = deserializeExpression(pos + 32);
    return node;
  }
  function deserializePrivateInExpression(pos) {
    let node = {
      type: "BinaryExpression",
      left: null,
      operator: "in",
      right: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.left = deserializePrivateIdentifier(pos + 16);
    node.right = deserializeExpression(pos + 48);
    return node;
  }
  function deserializeLogicalExpression(pos) {
    let node = {
      type: "LogicalExpression",
      left: null,
      operator: deserializeLogicalOperator(pos + 12),
      right: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.left = deserializeExpression(pos + 16);
    node.right = deserializeExpression(pos + 32);
    return node;
  }
  function deserializeConditionalExpression(pos) {
    let node = {
      type: "ConditionalExpression",
      test: null,
      consequent: null,
      alternate: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.test = deserializeExpression(pos + 16);
    node.consequent = deserializeExpression(pos + 32);
    node.alternate = deserializeExpression(pos + 48);
    return node;
  }
  function deserializeAssignmentExpression(pos) {
    let node = {
      type: "AssignmentExpression",
      operator: deserializeAssignmentOperator(pos + 12),
      left: null,
      right: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.left = deserializeAssignmentTarget(pos + 16);
    node.right = deserializeExpression(pos + 32);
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
    let node = {
        type: "ArrayPattern",
        decorators: [],
        elements: null,
        optional: false,
        typeAnnotation: null,
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      elements = deserializeVecArrayAssignmentTargetElement(pos + 16),
      rest = deserializeOptionBoxAssignmentTargetRest(pos + 40);
    rest !== null && elements.push(rest);
    node.elements = elements;
    return node;
  }
  function deserializeObjectAssignmentTarget(pos) {
    let node = {
        type: "ObjectPattern",
        decorators: [],
        properties: null,
        optional: false,
        typeAnnotation: null,
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      properties = deserializeVecAssignmentTargetProperty(pos + 16),
      rest = deserializeOptionBoxAssignmentTargetRest(pos + 40);
    rest !== null && properties.push(rest);
    node.properties = properties;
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
    let node = {
      type: "AssignmentPattern",
      decorators: [],
      left: null,
      right: null,
      optional: false,
      typeAnnotation: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.left = deserializeAssignmentTarget(pos + 16);
    node.right = deserializeExpression(pos + 32);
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
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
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
      },
      key = deserializeIdentifierReference(pos + 16),
      value = {
        type: "Identifier",
        decorators: [],
        name: key.name,
        optional: false,
        typeAnnotation: null,
        start: key.start,
        end: key.end,
      },
      init = deserializeOptionExpression(pos + 48);
    init !== null
      && (value = {
        type: "AssignmentPattern",
        decorators: [],
        left: value,
        right: init,
        optional: false,
        typeAnnotation: null,
        start,
        end,
      });
    node.key = key;
    node.value = value;
    return node;
  }
  function deserializeAssignmentTargetPropertyProperty(pos) {
    let node = {
      type: "Property",
      kind: "init",
      key: null,
      value: null,
      method: false,
      shorthand: false,
      computed: uint8[pos + 16] < 64,
      optional: false,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.key = deserializePropertyKey(pos + 16);
    node.value = deserializeAssignmentTargetMaybeDefault(pos + 32);
    return node;
  }
  function deserializeSequenceExpression(pos) {
    let node = {
      type: "SequenceExpression",
      expressions: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.expressions = deserializeVecExpression(pos + 16);
    return node;
  }
  function deserializeSuper(pos) {
    return {
      type: "Super",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeAwaitExpression(pos) {
    let node = {
      type: "AwaitExpression",
      argument: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.argument = deserializeExpression(pos + 16);
    return node;
  }
  function deserializeChainExpression(pos) {
    let node = {
      type: "ChainExpression",
      expression: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.expression = deserializeChainElement(pos + 16);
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
    node = {
      type: "ParenthesizedExpression",
      expression: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.expression = deserializeExpression(pos + 16);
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
    let node = {
      type: "ExpressionStatement",
      expression: null,
      directive: deserializeStr(pos + 64),
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.expression = deserializeStringLiteral(pos + 16);
    return node;
  }
  function deserializeBlockStatement(pos) {
    let node = {
      type: "BlockStatement",
      body: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.body = deserializeVecStatement(pos + 16);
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
    let node = {
      type: "VariableDeclaration",
      kind: deserializeVariableDeclarationKind(pos + 12),
      declarations: null,
      declare: uint8[pos + 13] === 1,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.declarations = deserializeVecVariableDeclarator(pos + 16);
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
    let node = {
        type: "VariableDeclarator",
        id: null,
        init: null,
        definite: uint8[pos + 12] === 1,
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      pattern = deserializeBindingPattern(pos + 16);
    {
      let typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 32);
      if (typeAnnotation !== null) {
        pattern.typeAnnotation = typeAnnotation;
        pattern.end = typeAnnotation.end;
      }
    }
    node.id = pattern;
    node.init = deserializeOptionExpression(pos + 40);
    return node;
  }
  function deserializeEmptyStatement(pos) {
    return {
      type: "EmptyStatement",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeExpressionStatement(pos) {
    let node = {
      type: "ExpressionStatement",
      expression: null,
      directive: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.expression = deserializeExpression(pos + 16);
    return node;
  }
  function deserializeIfStatement(pos) {
    var _2;
    let node = {
      type: "IfStatement",
      test: null,
      consequent: null,
      alternate: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.test = deserializeExpression(pos + 16);
    node.consequent = deserializeStatement(pos + 32);
    node.alternate = ((_2 = pos + 48), uint8[_2] === 255 ? null : deserializeStatement(_2));
    return node;
  }
  function deserializeDoWhileStatement(pos) {
    let node = {
      type: "DoWhileStatement",
      body: null,
      test: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.body = deserializeStatement(pos + 16);
    node.test = deserializeExpression(pos + 32);
    return node;
  }
  function deserializeWhileStatement(pos) {
    let node = {
      type: "WhileStatement",
      test: null,
      body: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.test = deserializeExpression(pos + 16);
    node.body = deserializeStatement(pos + 32);
    return node;
  }
  function deserializeForStatement(pos) {
    var _3;
    let node = {
      type: "ForStatement",
      init: null,
      test: null,
      update: null,
      body: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.init = ((_3 = pos + 16), uint8[_3] === 255 ? null : deserializeForStatementInit(_3));
    node.test = deserializeOptionExpression(pos + 32);
    node.update = deserializeOptionExpression(pos + 48);
    node.body = deserializeStatement(pos + 64);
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
    let node = {
      type: "ForInStatement",
      left: null,
      right: null,
      body: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.left = deserializeForStatementLeft(pos + 16);
    node.right = deserializeExpression(pos + 32);
    node.body = deserializeStatement(pos + 48);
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
    let node = {
      type: "ForOfStatement",
      await: uint8[pos + 64] === 1,
      left: null,
      right: null,
      body: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.left = deserializeForStatementLeft(pos + 16);
    node.right = deserializeExpression(pos + 32);
    node.body = deserializeStatement(pos + 48);
    return node;
  }
  function deserializeContinueStatement(pos) {
    let node = {
      type: "ContinueStatement",
      label: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.label = deserializeOptionLabelIdentifier(pos + 16);
    return node;
  }
  function deserializeBreakStatement(pos) {
    let node = {
      type: "BreakStatement",
      label: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.label = deserializeOptionLabelIdentifier(pos + 16);
    return node;
  }
  function deserializeReturnStatement(pos) {
    let node = {
      type: "ReturnStatement",
      argument: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.argument = deserializeOptionExpression(pos + 16);
    return node;
  }
  function deserializeWithStatement(pos) {
    let node = {
      type: "WithStatement",
      object: null,
      body: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.object = deserializeExpression(pos + 16);
    node.body = deserializeStatement(pos + 32);
    return node;
  }
  function deserializeSwitchStatement(pos) {
    let node = {
      type: "SwitchStatement",
      discriminant: null,
      cases: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.discriminant = deserializeExpression(pos + 16);
    node.cases = deserializeVecSwitchCase(pos + 32);
    return node;
  }
  function deserializeSwitchCase(pos) {
    let node = {
      type: "SwitchCase",
      test: null,
      consequent: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.test = deserializeOptionExpression(pos + 16);
    node.consequent = deserializeVecStatement(pos + 32);
    return node;
  }
  function deserializeLabeledStatement(pos) {
    let node = {
      type: "LabeledStatement",
      label: null,
      body: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.label = deserializeLabelIdentifier(pos + 16);
    node.body = deserializeStatement(pos + 48);
    return node;
  }
  function deserializeThrowStatement(pos) {
    let node = {
      type: "ThrowStatement",
      argument: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.argument = deserializeExpression(pos + 16);
    return node;
  }
  function deserializeTryStatement(pos) {
    var _4, _5;
    let node = {
      type: "TryStatement",
      block: null,
      handler: null,
      finalizer: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.block = deserializeBlockStatement(int32[(pos >> 2) + 4]);
    node.handler =
      ((_4 = pos + 24),
      int32[_4 >> 2] === 0 && int32[(_4 >> 2) + 1] === 0
        ? null
        : deserializeCatchClause(int32[_4 >> 2]));
    node.finalizer =
      ((_5 = pos + 32),
      int32[_5 >> 2] === 0 && int32[(_5 >> 2) + 1] === 0
        ? null
        : deserializeBlockStatement(int32[_5 >> 2]));
    return node;
  }
  function deserializeCatchClause(pos) {
    var _6;
    let node = {
      type: "CatchClause",
      param: null,
      body: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.param = ((_6 = pos + 16), uint8[_6 + 16] === 255 ? null : deserializeCatchParameter(_6));
    node.body = deserializeBlockStatement(int32[(pos >> 2) + 14]);
    return node;
  }
  function deserializeCatchParameter(pos) {
    let pattern = deserializeBindingPattern(pos + 16);
    {
      let typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 32);
      pattern.typeAnnotation = typeAnnotation;
      typeAnnotation !== null && (pattern.end = typeAnnotation.end);
    }
    return pattern;
  }
  function deserializeDebuggerStatement(pos) {
    return {
      type: "DebuggerStatement",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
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
    let node = {
      type: "AssignmentPattern",
      decorators: [],
      left: null,
      right: null,
      optional: false,
      typeAnnotation: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.left = deserializeBindingPattern(pos + 16);
    node.right = deserializeExpression(pos + 32);
    return node;
  }
  function deserializeObjectPattern(pos) {
    let node = {
        type: "ObjectPattern",
        decorators: [],
        properties: null,
        optional: false,
        typeAnnotation: null,
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      properties = deserializeVecBindingProperty(pos + 16),
      rest = deserializeOptionBoxBindingRestElement(pos + 40);
    rest !== null && properties.push(rest);
    node.properties = properties;
    return node;
  }
  function deserializeBindingProperty(pos) {
    let node = {
      type: "Property",
      kind: "init",
      key: null,
      value: null,
      method: false,
      shorthand: uint8[pos + 12] === 1,
      computed: uint8[pos + 16] < 64,
      optional: false,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.key = deserializePropertyKey(pos + 16);
    node.value = deserializeBindingPattern(pos + 32);
    return node;
  }
  function deserializeArrayPattern(pos) {
    let node = {
        type: "ArrayPattern",
        decorators: [],
        elements: null,
        optional: false,
        typeAnnotation: null,
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      elements = deserializeVecArrayPatternElement(pos + 16),
      rest = deserializeOptionBoxBindingRestElement(pos + 40);
    rest !== null && elements.push(rest);
    node.elements = elements;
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
  function deserializeFunction(pos) {
    var _7;
    let node = {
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
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      params = deserializeFormalParameters(int32[(pos >> 2) + 16]);
    {
      let thisParam = deserializeOptionBoxTSThisParameter(pos + 56);
      thisParam !== null && params.unshift(thisParam);
    }
    node.id = deserializeOptionBindingIdentifier(pos + 16);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 48);
    node.params = params;
    node.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 72);
    node.body =
      ((_7 = pos + 80),
      int32[_7 >> 2] === 0 && int32[(_7 >> 2) + 1] === 0
        ? null
        : deserializeFunctionBody(int32[_7 >> 2]));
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
    let params = deserializeVecFormalParameter(pos + 16),
      restFieldPos32 = (pos >> 2) + 10;
    if (int32[restFieldPos32] !== 0 && int32[restFieldPos32 + 1] !== 0) {
      pos = int32[restFieldPos32];
      let start,
        end,
        rest = {
          type: "RestElement",
          decorators: [],
          argument: null,
          optional: false,
          typeAnnotation: null,
          value: null,
          start: (start = int32[(pos >> 2) + 10]),
          end: (end = int32[(pos >> 2) + 11]),
        };
      rest.argument = deserializeBindingPattern(pos + 56);
      rest.decorators = deserializeVecDecorator(pos + 16);
      rest.decorators.length !== 0 && (start = rest.decorators[0].start);
      rest.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 72);
      rest.typeAnnotation !== null && (end = rest.typeAnnotation.end);
      rest.start = start;
      rest.end = end;
      params.push(rest);
    }
    return params;
  }
  function deserializeFormalParameter(pos) {
    let param,
      initializerFieldPos32 = (pos >> 2) + 16,
      hasInitializer = int32[initializerFieldPos32] !== 0 && int32[initializerFieldPos32 + 1] !== 0;
    {
      let accessibility = deserializeOptionTSAccessibility(pos + 13),
        readonly = uint8[pos + 14] === 1,
        override = uint8[pos + 15] === 1;
      if (accessibility === null && !readonly && !override) {
        let optional = uint8[pos + 12] === 1;
        if (hasInitializer) {
          param = {
            type: "AssignmentPattern",
            decorators: null,
            left: null,
            right: null,
            optional,
            typeAnnotation: null,
            start: int32[pos >> 2],
            end: int32[(pos >> 2) + 1],
          };
          param.decorators = deserializeVecDecorator(pos + 16);
          param.left = deserializeBindingPattern(pos + 40);
          param.left.decorators = [];
          param.left.optional = false;
          let leftTypeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
          param.left.typeAnnotation = leftTypeAnnotation;
          leftTypeAnnotation !== null && (param.left.end = leftTypeAnnotation.end);
          param.right = deserializeOptionBoxExpression(pos + 64);
        } else {
          param = deserializeBindingPattern(pos + 40);
          param.decorators = deserializeVecDecorator(pos + 16);
          param.optional = optional;
          let typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
          param.typeAnnotation = typeAnnotation;
          typeAnnotation === null
            ? optional && (param.end = int32[(pos >> 2) + 1])
            : (param.end = typeAnnotation.end);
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
          start: int32[pos >> 2],
          end: int32[(pos >> 2) + 1],
        };
        param.decorators = deserializeVecDecorator(pos + 16);
        if (hasInitializer) {
          let pattern = deserializeBindingPattern(pos + 40),
            initializer = deserializeOptionBoxExpression(pos + 64),
            assignParam = {
              type: "AssignmentPattern",
              decorators: [],
              left: null,
              right: null,
              optional: false,
              typeAnnotation: null,
              start: pattern.start,
              end: initializer.end,
            };
          assignParam.left = pattern;
          pattern.decorators = [];
          pattern.optional = false;
          let patternTypeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
          pattern.typeAnnotation = patternTypeAnnotation;
          patternTypeAnnotation !== null && (pattern.end = patternTypeAnnotation.end);
          assignParam.right = initializer;
          param.parameter = assignParam;
        } else {
          param.parameter = deserializeBindingPattern(pos + 40);
          param.parameter.decorators = [];
          let paramOptional = uint8[pos + 12] === 1;
          param.parameter.optional = paramOptional;
          let paramTypeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
          param.parameter.typeAnnotation = paramTypeAnnotation;
          if (paramTypeAnnotation !== null) param.parameter.end = paramTypeAnnotation.end;
          else if (paramOptional) {
            let paramEnd = int32[(pos >> 2) + 1];
            param.parameter.end = paramEnd;
          }
        }
      }
    }
    return param;
  }
  function deserializeFunctionBody(pos) {
    let node = {
      type: "BlockStatement",
      body: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.body =
      int32[(pos >> 2) + 6] === 0
        ? deserializeVecStatement(pos + 40)
        : deserializeVecStatement(pos + 40, deserializeVecDirective(pos + 16));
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
    let node = {
      type: "ArrowFunctionExpression",
      expression: uint8[pos + 40] !== 64,
      async: uint8[pos + 56] === 1,
      typeParameters: null,
      params: null,
      returnType: null,
      body: null,
      id: null,
      generator: false,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    node.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
    node.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    node.body = deserializeArrowFunctionBody(pos + 40);
    return node;
  }
  function deserializeYieldExpression(pos) {
    let node = {
      type: "YieldExpression",
      delegate: uint8[pos + 12] === 1,
      argument: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.argument = deserializeOptionExpression(pos + 16);
    return node;
  }
  function deserializeClass(pos) {
    var _21, _22;
    let node = {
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
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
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
    node.body =
      ((_21 = int32[(pos >> 2) + 32]),
      (_22 = {
        type: "ClassBody",
        body: null,
        start: int32[_21 >> 2],
        end: int32[(_21 >> 2) + 1],
      }),
      (_22.body = deserializeVecClassElement(_21 + 16)),
      _22);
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
    let node = {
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
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.decorators = deserializeVecDecorator(pos + 16);
    node.key = deserializePropertyKey(pos + 40);
    node.value = deserializeFunction(int32[(pos >> 2) + 14]);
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
    let node = {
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
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.decorators = deserializeVecDecorator(pos + 16);
    node.key = deserializePropertyKey(pos + 40);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
    node.value = deserializeOptionExpression(pos + 64);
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
    return {
      type: "PrivateIdentifier",
      name: deserializeStr(pos + 16),
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeStaticBlock(pos) {
    let node = {
      type: "StaticBlock",
      body: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.body = deserializeVecStatement(pos + 16);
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
    let node = {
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
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.decorators = deserializeVecDecorator(pos + 16);
    node.key = deserializePropertyKey(pos + 40);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
    node.value = deserializeOptionExpression(pos + 64);
    return node;
  }
  function deserializeImportExpression(pos) {
    let node = {
      type: "ImportExpression",
      source: null,
      options: null,
      phase: deserializeOptionImportPhase(pos + 12),
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.source = deserializeExpression(pos + 16);
    node.options = deserializeOptionExpression(pos + 32);
    return node;
  }
  function deserializeImportDeclaration(pos) {
    var _8;
    let node = {
        type: "ImportDeclaration",
        specifiers: null,
        source: null,
        phase: deserializeOptionImportPhase(pos + 12),
        attributes: null,
        importKind: deserializeImportOrExportKind(pos + 13),
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      specifiers =
        ((_8 = pos + 16),
        int32[_8 >> 2] === 0 && int32[(_8 >> 2) + 1] === 0
          ? null
          : deserializeVecImportDeclarationSpecifier(_8));
    specifiers === null && (specifiers = []);
    let withClause = deserializeOptionBoxWithClause(pos + 88);
    node.specifiers = specifiers;
    node.source = deserializeStringLiteral(pos + 40);
    node.attributes = withClause === null ? [] : withClause.attributes;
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
    let node = {
      type: "ImportSpecifier",
      imported: null,
      local: null,
      importKind: deserializeImportOrExportKind(pos + 12),
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.imported = deserializeModuleExportName(pos + 16);
    node.local = deserializeBindingIdentifier(pos + 72);
    return node;
  }
  function deserializeImportDefaultSpecifier(pos) {
    let node = {
      type: "ImportDefaultSpecifier",
      local: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.local = deserializeBindingIdentifier(pos + 16);
    return node;
  }
  function deserializeImportNamespaceSpecifier(pos) {
    let node = {
      type: "ImportNamespaceSpecifier",
      local: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.local = deserializeBindingIdentifier(pos + 16);
    return node;
  }
  function deserializeImportAttribute(pos) {
    let node = {
      type: "ImportAttribute",
      key: null,
      value: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.key = deserializeImportAttributeKey(pos + 16);
    node.value = deserializeStringLiteral(pos + 72);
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
    let node = {
        type: "ExportNamedDeclaration",
        declaration: null,
        specifiers: [],
        source: null,
        exportKind: null,
        attributes: [],
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      declaration = deserializeDeclaration(pos + 16);
    node.declaration = declaration;
    node.exportKind =
      declaration.declare === true
      || declaration.type === "TSTypeAliasDeclaration"
      || declaration.type === "TSInterfaceDeclaration"
        ? "type"
        : "value";
    return node;
  }
  function deserializeExportNamedDeclaration(pos) {
    let node = {
      type: "ExportNamedDeclaration",
      declaration: null,
      specifiers: null,
      source: null,
      exportKind: deserializeImportOrExportKind(pos + 12),
      attributes: [],
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.specifiers = deserializeVecExportSpecifier(pos + 16);
    return node;
  }
  function deserializeExportFromDeclaration(pos) {
    let node = {
        type: "ExportNamedDeclaration",
        declaration: null,
        specifiers: null,
        source: null,
        exportKind: deserializeImportOrExportKind(pos + 12),
        attributes: null,
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      withClause = deserializeOptionBoxWithClause(pos + 88);
    node.specifiers = deserializeVecExportSpecifier(pos + 16);
    node.source = deserializeStringLiteral(pos + 40);
    node.attributes = withClause === null ? [] : withClause.attributes;
    return node;
  }
  function deserializeExportDefaultDeclaration(pos) {
    let node = {
      type: "ExportDefaultDeclaration",
      declaration: null,
      exportKind: "value",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.declaration = deserializeExportDefaultDeclarationKind(pos + 16);
    return node;
  }
  function deserializeExportAllDeclaration(pos) {
    var _9;
    let node = {
        type: "ExportAllDeclaration",
        exported: null,
        source: null,
        attributes: null,
        exportKind: deserializeImportOrExportKind(pos + 12),
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      withClause = deserializeOptionBoxWithClause(pos + 120);
    node.exported = ((_9 = pos + 16), uint8[_9] === 255 ? null : deserializeModuleExportName(_9));
    node.source = deserializeStringLiteral(pos + 72);
    node.attributes = withClause === null ? [] : withClause.attributes;
    return node;
  }
  function deserializeExportSpecifier(pos) {
    let node = {
      type: "ExportSpecifier",
      local: null,
      exported: null,
      exportKind: deserializeImportOrExportKind(pos + 12),
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.local = deserializeModuleExportName(pos + 16);
    node.exported = deserializeModuleExportName(pos + 72);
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
    let node = {
      type: "V8IntrinsicExpression",
      name: null,
      arguments: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.name = deserializeIdentifierName(pos + 16);
    node.arguments = deserializeVecArgument(pos + 48);
    return node;
  }
  function deserializeBooleanLiteral(pos) {
    let value = uint8[pos + 12] === 1,
      start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      node = {
        type: "Literal",
        value,
        raw: null,
        start,
        end,
      };
    node.raw = start === 0 && end === 0 ? null : value + "";
    return node;
  }
  function deserializeNullLiteral(pos) {
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1];
    return {
      type: "Literal",
      value: null,
      raw: start === 0 && end === 0 ? null : "null",
      start,
      end,
    };
  }
  function deserializeNumericLiteral(pos) {
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1];
    return {
      type: "Literal",
      value: float64[(pos >> 3) + 4],
      raw:
        int32[(pos >> 2) + 4] === 0 && int32[(pos >> 2) + 5] === 0
          ? null
          : sourceText.slice(start, end),
      start,
      end,
    };
  }
  function deserializeStringLiteral(pos) {
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1];
    return {
      type: "Literal",
      value: deserializeJSStr(pos + 16),
      raw:
        int32[(pos >> 2) + 8] === 0 && int32[(pos >> 2) + 9] === 0
          ? null
          : sourceText.slice(start, end),
      start,
      end,
    };
  }
  function deserializeBigIntLiteral(pos) {
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      bigint = deserializeStr(pos + 16);
    return {
      type: "Literal",
      value: BigInt(bigint),
      raw:
        int32[(pos >> 2) + 8] === 0 && int32[(pos >> 2) + 9] === 0
          ? null
          : sourceText.slice(start, end),
      bigint,
      start,
      end,
    };
  }
  function deserializeRegExpLiteral(pos) {
    var _10;
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      node = {
        type: "Literal",
        value: null,
        raw:
          int32[(pos >> 2) + 12] === 0 && int32[(pos >> 2) + 13] === 0
            ? null
            : sourceText.slice(start, end),
        regex: null,
        start,
        end,
      },
      regex =
        ((_10 = pos + 16),
        {
          pattern: deserializeStr(_10),
          flags: deserializeRegExpFlags(_10 + 24),
        }),
      value = null;
    try {
      value = new RegExp(regex.pattern, regex.flags);
    } catch {}
    node.value = value;
    node.regex = regex;
    return node;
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
    var _23, _24, _11;
    let node = {
        type: "JSXElement",
        openingElement: null,
        children: null,
        closingElement: null,
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      closingElement =
        ((_11 = pos + 48),
        int32[_11 >> 2] === 0 && int32[(_11 >> 2) + 1] === 0
          ? null
          : ((_23 = int32[_11 >> 2]),
            (_24 = {
              type: "JSXClosingElement",
              name: null,
              start: int32[_23 >> 2],
              end: int32[(_23 >> 2) + 1],
            }),
            (_24.name = deserializeJSXElementName(_23 + 16)),
            _24)),
      openingElement = deserializeJSXOpeningElement(int32[(pos >> 2) + 4]);
    closingElement === null && (openingElement.selfClosing = true);
    node.openingElement = openingElement;
    node.children = deserializeVecJSXChild(pos + 24);
    node.closingElement = closingElement;
    return node;
  }
  function deserializeJSXOpeningElement(pos) {
    let node = {
      type: "JSXOpeningElement",
      name: null,
      typeArguments: null,
      attributes: null,
      selfClosing: false,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.name = deserializeJSXElementName(pos + 16);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    node.attributes = deserializeVecJSXAttributeItem(pos + 40);
    return node;
  }
  function deserializeJSXFragment(pos) {
    var _25, _26;
    let node = {
      type: "JSXFragment",
      openingFragment: null,
      children: null,
      closingFragment: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.openingFragment =
      ((_25 = pos + 16),
      {
        type: "JSXOpeningFragment",
        start: int32[_25 >> 2],
        end: int32[(_25 >> 2) + 1],
      });
    node.children = deserializeVecJSXChild(pos + 32);
    node.closingFragment =
      ((_26 = pos + 56),
      {
        type: "JSXClosingFragment",
        start: int32[_26 >> 2],
        end: int32[(_26 >> 2) + 1],
      });
    return node;
  }
  function deserializeJSXElementName(pos) {
    switch (uint8[pos]) {
      case 0:
        return deserializeJSXIdentifier(int32[(pos >> 2) + 2]);
      case 1:
        let ident = deserializeIdentifierReference(int32[(pos >> 2) + 2]);
        return {
          type: "JSXIdentifier",
          name: ident.name,
          start: ident.start,
          end: ident.end,
        };
      case 2:
        return deserializeJSXNamespacedName(int32[(pos >> 2) + 2]);
      case 3:
        return deserializeJSXMemberExpression(int32[(pos >> 2) + 2]);
      case 4:
        let thisExpr = deserializeThisExpression(int32[(pos >> 2) + 2]);
        return {
          type: "JSXIdentifier",
          name: "this",
          start: thisExpr.start,
          end: thisExpr.end,
        };
      default:
        throw Error(`Unexpected discriminant ${uint8[pos]} for JSXElementName`);
    }
  }
  function deserializeJSXNamespacedName(pos) {
    let node = {
      type: "JSXNamespacedName",
      namespace: null,
      name: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.namespace = deserializeJSXIdentifier(pos + 16);
    node.name = deserializeJSXIdentifier(pos + 48);
    return node;
  }
  function deserializeJSXMemberExpression(pos) {
    let node = {
      type: "JSXMemberExpression",
      object: null,
      property: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.object = deserializeJSXMemberExpressionObject(pos + 16);
    node.property = deserializeJSXIdentifier(pos + 32);
    return node;
  }
  function deserializeJSXMemberExpressionObject(pos) {
    switch (uint8[pos]) {
      case 0:
        let ident = deserializeIdentifierReference(int32[(pos >> 2) + 2]);
        return {
          type: "JSXIdentifier",
          name: ident.name,
          start: ident.start,
          end: ident.end,
        };
      case 1:
        return deserializeJSXMemberExpression(int32[(pos >> 2) + 2]);
      case 2:
        let thisExpr = deserializeThisExpression(int32[(pos >> 2) + 2]);
        return {
          type: "JSXIdentifier",
          name: "this",
          start: thisExpr.start,
          end: thisExpr.end,
        };
      default:
        throw Error(`Unexpected discriminant ${uint8[pos]} for JSXMemberExpressionObject`);
    }
  }
  function deserializeJSXExpressionContainer(pos) {
    let node = {
      type: "JSXExpressionContainer",
      expression: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.expression = deserializeJSXExpression(pos + 16);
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
    return {
      type: "JSXEmptyExpression",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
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
    var _12;
    let node = {
      type: "JSXAttribute",
      name: null,
      value: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.name = deserializeJSXAttributeName(pos + 16);
    node.value = ((_12 = pos + 32), uint8[_12] === 255 ? null : deserializeJSXAttributeValue(_12));
    return node;
  }
  function deserializeJSXSpreadAttribute(pos) {
    let node = {
      type: "JSXSpreadAttribute",
      argument: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.argument = deserializeExpression(pos + 16);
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
    return {
      type: "JSXIdentifier",
      name: deserializeStr(pos + 16),
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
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
    let node = {
      type: "JSXSpreadChild",
      expression: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.expression = deserializeExpression(pos + 16);
    return node;
  }
  function deserializeJSXText(pos) {
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1];
    return {
      type: "JSXText",
      value: deserializeStr(pos + 16),
      raw:
        int32[(pos >> 2) + 8] === 0 && int32[(pos >> 2) + 9] === 0
          ? null
          : sourceText.slice(start, end),
      start,
      end,
    };
  }
  function deserializeTSEnumDeclaration(pos) {
    var _27, _28;
    let node = {
      type: "TSEnumDeclaration",
      id: null,
      body: null,
      const: uint8[pos + 12] === 1,
      declare: uint8[pos + 13] === 1,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.id = deserializeBindingIdentifier(pos + 16);
    node.body =
      ((_27 = pos + 48),
      (_28 = {
        type: "TSEnumBody",
        members: null,
        start: int32[_27 >> 2],
        end: int32[(_27 >> 2) + 1],
      }),
      (_28.members = deserializeVecTSEnumMember(_27 + 16)),
      _28);
    return node;
  }
  function deserializeTSEnumMember(pos) {
    let node = {
      type: "TSEnumMember",
      id: null,
      initializer: null,
      computed: uint8[pos + 16] > 1,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.id = deserializeTSEnumMemberName(pos + 16);
    node.initializer = deserializeOptionExpression(pos + 32);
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
    let node = {
      type: "TSTypeAnnotation",
      typeAnnotation: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.typeAnnotation = deserializeTSType(pos + 16);
    return node;
  }
  function deserializeTSLiteralType(pos) {
    let node = {
      type: "TSLiteralType",
      literal: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.literal = deserializeTSLiteral(pos + 16);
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
    let node = {
      type: "TSConditionalType",
      checkType: null,
      extendsType: null,
      trueType: null,
      falseType: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.checkType = deserializeTSType(pos + 16);
    node.extendsType = deserializeTSType(pos + 32);
    node.trueType = deserializeTSType(pos + 48);
    node.falseType = deserializeTSType(pos + 64);
    return node;
  }
  function deserializeTSUnionType(pos) {
    let node = {
      type: "TSUnionType",
      types: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.types = deserializeVecTSType(pos + 16);
    return node;
  }
  function deserializeTSIntersectionType(pos) {
    let node = {
      type: "TSIntersectionType",
      types: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.types = deserializeVecTSType(pos + 16);
    return node;
  }
  function deserializeTSParenthesizedType(pos) {
    let node;
    node = {
      type: "TSParenthesizedType",
      typeAnnotation: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.typeAnnotation = deserializeTSType(pos + 16);
    return node;
  }
  function deserializeTSTypeOperator(pos) {
    let node = {
      type: "TSTypeOperator",
      operator: deserializeTSTypeOperatorOperator(pos + 12),
      typeAnnotation: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.typeAnnotation = deserializeTSType(pos + 16);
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
    let node = {
      type: "TSArrayType",
      elementType: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.elementType = deserializeTSType(pos + 16);
    return node;
  }
  function deserializeTSIndexedAccessType(pos) {
    let node = {
      type: "TSIndexedAccessType",
      objectType: null,
      indexType: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.objectType = deserializeTSType(pos + 16);
    node.indexType = deserializeTSType(pos + 32);
    return node;
  }
  function deserializeTSTupleType(pos) {
    let node = {
      type: "TSTupleType",
      elementTypes: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.elementTypes = deserializeVecTSTupleElement(pos + 16);
    return node;
  }
  function deserializeTSNamedTupleMember(pos) {
    let node = {
      type: "TSNamedTupleMember",
      label: null,
      elementType: null,
      optional: uint8[pos + 12] === 1,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.label = deserializeIdentifierName(pos + 16);
    node.elementType = deserializeTSTupleElement(pos + 48);
    return node;
  }
  function deserializeTSOptionalType(pos) {
    let node = {
      type: "TSOptionalType",
      typeAnnotation: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.typeAnnotation = deserializeTSType(pos + 16);
    return node;
  }
  function deserializeTSRestType(pos) {
    let node = {
      type: "TSRestType",
      typeAnnotation: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.typeAnnotation = deserializeTSType(pos + 16);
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
    return {
      type: "TSAnyKeyword",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeTSStringKeyword(pos) {
    return {
      type: "TSStringKeyword",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeTSBooleanKeyword(pos) {
    return {
      type: "TSBooleanKeyword",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeTSNumberKeyword(pos) {
    return {
      type: "TSNumberKeyword",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeTSNeverKeyword(pos) {
    return {
      type: "TSNeverKeyword",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeTSIntrinsicKeyword(pos) {
    return {
      type: "TSIntrinsicKeyword",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeTSUnknownKeyword(pos) {
    return {
      type: "TSUnknownKeyword",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeTSNullKeyword(pos) {
    return {
      type: "TSNullKeyword",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeTSUndefinedKeyword(pos) {
    return {
      type: "TSUndefinedKeyword",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeTSVoidKeyword(pos) {
    return {
      type: "TSVoidKeyword",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeTSSymbolKeyword(pos) {
    return {
      type: "TSSymbolKeyword",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeTSThisType(pos) {
    return {
      type: "TSThisType",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeTSObjectKeyword(pos) {
    return {
      type: "TSObjectKeyword",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeTSBigIntKeyword(pos) {
    return {
      type: "TSBigIntKeyword",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeTSTypeReference(pos) {
    let node = {
      type: "TSTypeReference",
      typeName: null,
      typeArguments: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.typeName = deserializeTSTypeName(pos + 16);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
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
    let node = {
      type: "TSQualifiedName",
      left: null,
      right: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.left = deserializeTSTypeName(pos + 16);
    node.right = deserializeIdentifierName(pos + 32);
    return node;
  }
  function deserializeTSTypeParameterInstantiation(pos) {
    let node = {
      type: "TSTypeParameterInstantiation",
      params: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.params = deserializeVecTSType(pos + 16);
    return node;
  }
  function deserializeTSTypeParameter(pos) {
    let node = {
      type: "TSTypeParameter",
      name: null,
      constraint: null,
      default: null,
      in: uint8[pos + 12] === 1,
      out: uint8[pos + 13] === 1,
      const: uint8[pos + 14] === 1,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.name = deserializeBindingIdentifier(pos + 16);
    node.constraint = deserializeOptionTSType(pos + 48);
    node.default = deserializeOptionTSType(pos + 64);
    return node;
  }
  function deserializeTSTypeAliasDeclaration(pos) {
    let node = {
      type: "TSTypeAliasDeclaration",
      id: null,
      typeParameters: null,
      typeAnnotation: null,
      declare: uint8[pos + 72] === 1,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.id = deserializeBindingIdentifier(pos + 16);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 48);
    node.typeAnnotation = deserializeTSType(pos + 56);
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
    let node = {
        type: "TSClassImplements",
        expression: null,
        typeArguments: null,
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      expression = deserializeTSTypeName(pos + 16);
    if (expression.type === "TSQualifiedName") {
      let object = expression.left,
        { right } = expression,
        previous = (expression = {
          type: "MemberExpression",
          object,
          property: right,
          optional: false,
          computed: false,
          start: expression.start,
          end: expression.end,
        });
      for (; object.type === "TSQualifiedName";) {
        let { left, right } = object;
        previous = previous.object = {
          type: "MemberExpression",
          object: left,
          property: right,
          optional: false,
          computed: false,
          start: object.start,
          end: object.end,
        };
        object = left;
      }
    }
    node.expression = expression;
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    return node;
  }
  function deserializeTSInterfaceDeclaration(pos) {
    var _29, _30;
    let node = {
      type: "TSInterfaceDeclaration",
      id: null,
      typeParameters: null,
      extends: null,
      body: null,
      declare: uint8[pos + 88] === 1,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.id = deserializeBindingIdentifier(pos + 16);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 48);
    node.extends = deserializeVecTSInterfaceHeritage(pos + 56);
    node.body =
      ((_29 = int32[(pos >> 2) + 20]),
      (_30 = {
        type: "TSInterfaceBody",
        body: null,
        start: int32[_29 >> 2],
        end: int32[(_29 >> 2) + 1],
      }),
      (_30.body = deserializeVecTSSignature(_29 + 16)),
      _30);
    return node;
  }
  function deserializeTSPropertySignature(pos) {
    let node = {
      type: "TSPropertySignature",
      computed: uint8[pos + 16] < 64,
      optional: uint8[pos + 12] === 1,
      readonly: uint8[pos + 13] === 1,
      key: null,
      typeAnnotation: null,
      accessibility: null,
      static: false,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.key = deserializePropertyKey(pos + 16);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 32);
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
    var _31, _32;
    let node = {
      type: "TSIndexSignature",
      parameters: null,
      typeAnnotation: null,
      readonly: uint8[pos + 12] === 1,
      static: uint8[pos + 13] === 1,
      accessibility: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.parameters = [
      ((_31 = pos + 16),
      (_32 = {
        type: "Identifier",
        decorators: [],
        name: deserializeStr(_31 + 16),
        optional: false,
        typeAnnotation: null,
        start: int32[_31 >> 2],
        end: int32[(_31 >> 2) + 1],
      }),
      (_32.typeAnnotation = deserializeTSTypeAnnotation(int32[(_31 >> 2) + 8])),
      _32),
    ];
    node.typeAnnotation = deserializeTSTypeAnnotation(int32[(pos >> 2) + 14]);
    return node;
  }
  function deserializeTSCallSignatureDeclaration(pos) {
    let node = {
        type: "TSCallSignatureDeclaration",
        typeParameters: null,
        params: null,
        returnType: null,
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      params = deserializeFormalParameters(int32[(pos >> 2) + 8]),
      thisParam = deserializeOptionBoxTSThisParameter(pos + 24);
    thisParam !== null && params.unshift(thisParam);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    node.params = params;
    node.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 40);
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
    let node = {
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
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      params = deserializeFormalParameters(int32[(pos >> 2) + 12]),
      thisParam = deserializeOptionBoxTSThisParameter(pos + 40);
    thisParam !== null && params.unshift(thisParam);
    node.key = deserializePropertyKey(pos + 16);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 32);
    node.params = params;
    node.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 56);
    return node;
  }
  function deserializeTSConstructSignatureDeclaration(pos) {
    let node = {
      type: "TSConstructSignatureDeclaration",
      typeParameters: null,
      params: null,
      returnType: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    node.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
    node.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    return node;
  }
  function deserializeTSInterfaceHeritage(pos) {
    let node = {
        type: "TSInterfaceHeritage",
        expression: null,
        typeArguments: null,
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      expression = deserializeTSTypeName(pos + 16);
    if (expression.type === "TSQualifiedName") {
      let object = expression.left,
        { right } = expression,
        previous = (expression = {
          type: "MemberExpression",
          object,
          property: right,
          optional: false,
          computed: false,
          start: expression.start,
          end: expression.end,
        });
      for (; object.type === "TSQualifiedName";) {
        let { left, right } = object;
        previous = previous.object = {
          type: "MemberExpression",
          object: left,
          property: right,
          optional: false,
          computed: false,
          start: object.start,
          end: object.end,
        };
        object = left;
      }
    }
    node.expression = expression;
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    return node;
  }
  function deserializeTSTypePredicate(pos) {
    let node = {
      type: "TSTypePredicate",
      parameterName: null,
      asserts: uint8[pos + 12] === 1,
      typeAnnotation: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.parameterName = deserializeTSTypePredicateName(pos + 16);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 32);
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
    var _13;
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      declare = uint8[pos + 80] === 1,
      withClause = deserializeOptionBoxWithClause(pos + 64),
      body =
        ((_13 = pos + 72),
        int32[_13 >> 2] === 0 && int32[(_13 >> 2) + 1] === 0
          ? null
          : deserializeTSModuleBlock(int32[_13 >> 2])),
      node = {
        type: "TSModuleDeclaration",
        id: null,
        ...(withClause !== null && { attributes: withClause.attributes }),
        ...(body !== null && { body }),
        kind: "module",
        declare,
        global: false,
        start,
        end,
      };
    node.id = deserializeStringLiteral(pos + 16);
    return node;
  }
  function deserializeTSNamespaceDeclaration(pos) {
    let kind = deserializeTSNamespaceDeclarationKind(pos + 64),
      start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      declare = uint8[pos + 65] === 1,
      body = deserializeTSNamespaceDeclarationBody(pos + 48),
      node = {
        type: "TSModuleDeclaration",
        id: null,
        body,
        kind,
        declare,
        global: false,
        start,
        end,
      },
      id = deserializeBindingIdentifier(pos + 16);
    if (body.type === "TSModuleBlock") node.id = id;
    else {
      let innerId = body.id;
      if (innerId.type === "Identifier")
        node.id = {
          type: "TSQualifiedName",
          left: id,
          right: innerId,
          start: id.start,
          end: innerId.end,
        };
      else {
        // Replace `left` of innermost `TSQualifiedName` with a nested `TSQualifiedName` with
        // `id` of this namespace on left, and previous `left` on right.
        node.id = innerId;
        let { start } = id;
        for (;;) {
          innerId.start = start;
          if (innerId.left.type === "Identifier") break;
          innerId = innerId.left;
        }
        let right = innerId.left;
        innerId.left = {
          type: "TSQualifiedName",
          left: id,
          right,
          start,
          end: right.end,
        };
      }
      body = body.body;
      node.body = body;
    }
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
    let node = {
      type: "TSModuleDeclaration",
      id: null,
      body: null,
      kind: "global",
      declare: uint8[pos + 88] === 1,
      global: true,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.id = {
      type: "Identifier",
      decorators: [],
      name: "global",
      optional: false,
      typeAnnotation: null,
      start: int32[(pos >> 2) + 4],
      end: int32[(pos >> 2) + 5],
    };
    node.body = deserializeTSModuleBlock(pos + 24);
    return node;
  }
  function deserializeTSModuleBlock(pos) {
    let node = {
      type: "TSModuleBlock",
      body: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.body =
      int32[(pos >> 2) + 6] === 0
        ? deserializeVecStatement(pos + 40)
        : deserializeVecStatement(pos + 40, deserializeVecDirective(pos + 16));
    return node;
  }
  function deserializeTSTypeLiteral(pos) {
    let node = {
      type: "TSTypeLiteral",
      members: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.members = deserializeVecTSSignature(pos + 16);
    return node;
  }
  function deserializeTSInferType(pos) {
    let node = {
      type: "TSInferType",
      typeParameter: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.typeParameter = deserializeTSTypeParameter(int32[(pos >> 2) + 4]);
    return node;
  }
  function deserializeTSTypeQuery(pos) {
    let node = {
      type: "TSTypeQuery",
      exprName: null,
      typeArguments: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.exprName = deserializeTSTypeQueryExprName(pos + 16);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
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
    var _14, _15;
    let node = {
      type: "TSImportType",
      source: null,
      options: null,
      qualifier: null,
      typeArguments: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.source = deserializeStringLiteral(pos + 16);
    node.options =
      ((_14 = pos + 64),
      int32[_14 >> 2] === 0 && int32[(_14 >> 2) + 1] === 0
        ? null
        : deserializeObjectExpression(int32[_14 >> 2]));
    node.qualifier =
      ((_15 = pos + 72), uint8[_15] === 2 ? null : deserializeTSImportTypeQualifier(_15));
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 88);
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
    let node = {
      type: "TSQualifiedName",
      left: null,
      right: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.left = deserializeTSImportTypeQualifier(pos + 16);
    node.right = deserializeIdentifierName(pos + 32);
    return node;
  }
  function deserializeTSFunctionType(pos) {
    let node = {
        type: "TSFunctionType",
        typeParameters: null,
        params: null,
        returnType: null,
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      params = deserializeFormalParameters(int32[(pos >> 2) + 8]),
      thisParam = deserializeOptionBoxTSThisParameter(pos + 24);
    thisParam !== null && params.unshift(thisParam);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    node.params = params;
    node.returnType = deserializeTSTypeAnnotation(int32[(pos >> 2) + 10]);
    return node;
  }
  function deserializeTSConstructorType(pos) {
    let node = {
      type: "TSConstructorType",
      abstract: uint8[pos + 40] === 1,
      typeParameters: null,
      params: null,
      returnType: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    node.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
    node.returnType = deserializeTSTypeAnnotation(int32[(pos >> 2) + 8]);
    return node;
  }
  function deserializeTSMappedType(pos) {
    let node = {
        type: "TSMappedType",
        key: null,
        constraint: null,
        nameType: null,
        typeAnnotation: null,
        optional: null,
        readonly: deserializeOptionTSMappedTypeModifierOperator(pos + 97),
        start: int32[pos >> 2],
        end: int32[(pos >> 2) + 1],
      },
      optional = deserializeOptionTSMappedTypeModifierOperator(pos + 96);
    optional === null && (optional = false);
    node.key = deserializeBindingIdentifier(pos + 16);
    node.constraint = deserializeTSType(pos + 48);
    node.nameType = deserializeOptionTSType(pos + 64);
    node.typeAnnotation = deserializeOptionTSType(pos + 80);
    node.optional = optional;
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
    let node = {
      type: "TSTemplateLiteralType",
      quasis: null,
      types: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.quasis = deserializeVecTemplateElement(pos + 16);
    node.types = deserializeVecTSType(pos + 40);
    return node;
  }
  function deserializeTSAsExpression(pos) {
    let node = {
      type: "TSAsExpression",
      expression: null,
      typeAnnotation: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.expression = deserializeExpression(pos + 16);
    node.typeAnnotation = deserializeTSType(pos + 32);
    return node;
  }
  function deserializeTSSatisfiesExpression(pos) {
    let node = {
      type: "TSSatisfiesExpression",
      expression: null,
      typeAnnotation: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.expression = deserializeExpression(pos + 16);
    node.typeAnnotation = deserializeTSType(pos + 32);
    return node;
  }
  function deserializeTSTypeAssertion(pos) {
    let node = {
      type: "TSTypeAssertion",
      typeAnnotation: null,
      expression: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.typeAnnotation = deserializeTSType(pos + 16);
    node.expression = deserializeExpression(pos + 32);
    return node;
  }
  function deserializeTSImportEqualsDeclaration(pos) {
    let node = {
      type: "TSImportEqualsDeclaration",
      id: null,
      moduleReference: null,
      importKind: deserializeImportOrExportKind(pos + 12),
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.id = deserializeBindingIdentifier(pos + 16);
    node.moduleReference = deserializeTSModuleReference(pos + 48);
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
    let node = {
      type: "TSExternalModuleReference",
      expression: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.expression = deserializeStringLiteral(pos + 16);
    return node;
  }
  function deserializeTSNonNullExpression(pos) {
    let node = {
      type: "TSNonNullExpression",
      expression: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.expression = deserializeExpression(pos + 16);
    return node;
  }
  function deserializeDecorator(pos) {
    let node = {
      type: "Decorator",
      expression: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.expression = deserializeExpression(pos + 16);
    return node;
  }
  function deserializeTSExportAssignment(pos) {
    let node = {
      type: "TSExportAssignment",
      expression: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.expression = deserializeExpression(pos + 16);
    return node;
  }
  function deserializeTSNamespaceExportDeclaration(pos) {
    let node = {
      type: "TSNamespaceExportDeclaration",
      id: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.id = deserializeIdentifierName(pos + 16);
    return node;
  }
  function deserializeTSInstantiationExpression(pos) {
    let node = {
      type: "TSInstantiationExpression",
      expression: null,
      typeArguments: null,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.expression = deserializeExpression(pos + 16);
    node.typeArguments = deserializeTSTypeParameterInstantiation(int32[(pos >> 2) + 8]);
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
    let node = {
      type: "TSJSDocNullableType",
      typeAnnotation: null,
      postfix: uint8[pos + 12] === 1,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.typeAnnotation = deserializeTSType(pos + 16);
    return node;
  }
  function deserializeJSDocNonNullableType(pos) {
    let node = {
      type: "TSJSDocNonNullableType",
      typeAnnotation: null,
      postfix: uint8[pos + 12] === 1,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
    node.typeAnnotation = deserializeTSType(pos + 16);
    return node;
  }
  function deserializeJSDocUnknownType(pos) {
    return {
      type: "TSJSDocUnknownType",
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeCommentKind(pos) {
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
        throw Error(`Unexpected discriminant ${uint8[pos]} for CommentKind`);
    }
  }
  function deserializeComment(pos) {
    let type = deserializeCommentKind(pos + 17),
      start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      kind = uint8[pos + 17];
    return {
      type,
      value: sourceText.slice(start + (kind < 3 ? 2 : kind), end - (type === "Line" ? 0 : 2)),
      start,
      end,
    };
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
  function deserializeSpan(pos) {
    return {
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeNameSpan(pos) {
    return {
      value: deserializeStr(pos + 8),
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeImportEntry(pos) {
    return {
      importName: deserializeImportImportName(pos + 32),
      localName: deserializeNameSpan(pos + 64),
      isType: uint8[pos + 88] === 1,
    };
  }
  function deserializeImportImportName(pos) {
    switch (uint8[pos]) {
      case 0:
        var nameSpan = deserializeNameSpan(pos + 8);
        return {
          kind: "Name",
          name: nameSpan.value,
          start: nameSpan.start,
          end: nameSpan.end,
        };
      case 1:
        return {
          kind: "NamespaceObject",
          name: null,
          start: null,
          end: null,
        };
      case 2:
        var { start, end } = deserializeSpan(pos + 8);
        return {
          kind: "Default",
          name: null,
          start,
          end,
        };
      case 3:
        var { start, end } = deserializeSpan(pos + 8);
        return {
          kind: "Source",
          name: null,
          start,
          end,
        };
      default:
        throw Error(`Unexpected discriminant ${uint8[pos]} for ImportImportName`);
    }
  }
  function deserializeExportEntry(pos) {
    var _16;
    return {
      moduleRequest:
        ((_16 = pos + 16),
        int32[(_16 >> 2) + 2] === 0 && int32[(_16 >> 2) + 3] === 0
          ? null
          : deserializeNameSpan(_16)),
      importName: deserializeExportImportName(pos + 40),
      exportName: deserializeExportExportName(pos + 72),
      localName: deserializeExportLocalName(pos + 104),
      isType: uint8[pos + 136] === 1,
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeExportImportName(pos) {
    switch (uint8[pos]) {
      case 0:
        var nameSpan = deserializeNameSpan(pos + 8);
        return {
          kind: "Name",
          name: nameSpan.value,
          start: nameSpan.start,
          end: nameSpan.end,
        };
      case 1:
        return {
          kind: "All",
          name: null,
          start: null,
          end: null,
        };
      case 2:
        return {
          kind: "AllButDefault",
          name: null,
          start: null,
          end: null,
        };
      case 3:
        return {
          kind: "None",
          name: null,
          start: null,
          end: null,
        };
      case 4:
        var { start, end } = deserializeSpan(pos + 8);
        return {
          kind: "Source",
          name: null,
          start,
          end,
        };
      default:
        throw Error(`Unexpected discriminant ${uint8[pos]} for ExportImportName`);
    }
  }
  function deserializeExportExportName(pos) {
    switch (uint8[pos]) {
      case 0:
        var nameSpan = deserializeNameSpan(pos + 8);
        return {
          kind: "Name",
          name: nameSpan.value,
          start: nameSpan.start,
          end: nameSpan.end,
        };
      case 1:
        var { start, end } = deserializeSpan(pos + 8);
        return {
          kind: "Default",
          name: null,
          start,
          end,
        };
      case 2:
        return {
          kind: "None",
          name: null,
          start: null,
          end: null,
        };
      default:
        throw Error(`Unexpected discriminant ${uint8[pos]} for ExportExportName`);
    }
  }
  function deserializeExportLocalName(pos) {
    switch (uint8[pos]) {
      case 0:
        var nameSpan = deserializeNameSpan(pos + 8);
        return {
          kind: "Name",
          name: nameSpan.value,
          start: nameSpan.start,
          end: nameSpan.end,
        };
      case 1:
        var nameSpan = deserializeNameSpan(pos + 8);
        return {
          kind: "Default",
          name: nameSpan.value,
          start: nameSpan.start,
          end: nameSpan.end,
        };
      case 2:
        return {
          kind: "None",
          name: null,
          start: null,
          end: null,
        };
      default:
        throw Error(`Unexpected discriminant ${uint8[pos]} for ExportLocalName`);
    }
  }
  function deserializeDynamicImport(pos) {
    return {
      moduleRequest: deserializeSpan(pos + 8),
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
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
  function deserializeError(pos) {
    var _33, _17;
    return {
      severity: deserializeErrorSeverity(pos + 80),
      message: deserializeStr(pos),
      labels: deserializeVecErrorLabel(pos + 16),
      helpMessage: deserializeOptionStr(pos + 40),
      codeframe: deserializeStr(pos + 56),
      code:
        ((_17 = pos + 72),
        int32[_17 >> 2] === 0 && int32[(_17 >> 2) + 1] === 0
          ? null
          : ((_33 = int32[_17 >> 2]),
            {
              scope: deserializeOptionStr(_33),
              name: deserializeOptionStr(_33 + 16),
            })),
    };
  }
  function deserializeErrorSeverity(pos) {
    switch (uint8[pos]) {
      case 0:
        return "Error";
      case 1:
        return "Warning";
      case 2:
        return "Advice";
      default:
        throw Error(`Unexpected discriminant ${uint8[pos]} for ErrorSeverity`);
    }
  }
  function deserializeErrorLabel(pos) {
    return {
      message: deserializeOptionStr(pos + 8),
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeStaticImport(pos) {
    return {
      moduleRequest: deserializeNameSpan(pos + 8),
      entries: deserializeVecImportEntry(pos + 32),
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeStaticExport(pos) {
    return {
      entries: deserializeVecExportEntry(pos + 8),
      start: int32[pos >> 2],
      end: int32[(pos >> 2) + 1],
    };
  }
  function deserializeStr(pos) {
    let pos32 = pos >> 2,
      len = int32[pos32 + 2];
    pos = int32[pos32];
    // String which starts at or after end of last non-ASCII character in source text
    // is within source text, and all ASCII. So slice it from `sourceTextLatin`.
    if (pos >= lastNonAsciiCharEndPos) return sourceTextLatin.substr(pos - sourceStartPos, len);
    let end = pos + len,
      isInSourceRegion = pos >= sourceStartPos;
    if (isInSourceRegion && end <= firstNonAsciiPos)
      return sourceTextLatin.substr(pos - sourceStartPos, len);
    if (len === 0) return "";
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
  function deserializeVecComment(pos) {
    let pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeComment(pos);
      pos += 24;
    }
    return arr;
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
    var _34, _35;
    return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
      ? null
      : ((_34 = int32[pos >> 2]),
        (_35 = {
          type: "RestElement",
          decorators: [],
          argument: null,
          optional: false,
          typeAnnotation: null,
          value: null,
          start: int32[_34 >> 2],
          end: int32[(_34 >> 2) + 1],
        }),
        (_35.argument = deserializeAssignmentTarget(_34 + 16)),
        _35);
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
    var _36, _37;
    return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
      ? null
      : ((_36 = int32[pos >> 2]),
        (_37 = {
          type: "RestElement",
          decorators: [],
          argument: null,
          optional: false,
          typeAnnotation: null,
          value: null,
          start: int32[_36 >> 2],
          end: int32[(_36 >> 2) + 1],
        }),
        (_37.argument = deserializeBindingPattern(_36 + 16)),
        _37);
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
    var _38, _39;
    return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
      ? null
      : ((_38 = int32[pos >> 2]),
        (_39 = {
          type: "TSTypeParameterDeclaration",
          params: null,
          start: int32[_38 >> 2],
          end: int32[(_38 >> 2) + 1],
        }),
        (_39.params = deserializeVecTSTypeParameter(_38 + 16)),
        _39);
  }
  function deserializeOptionBoxTSThisParameter(pos) {
    var _40, _41;
    return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
      ? null
      : ((_40 = int32[pos >> 2]),
        (_41 = {
          type: "Identifier",
          decorators: [],
          name: "this",
          optional: false,
          typeAnnotation: null,
          start: int32[_40 >> 2],
          end: int32[(_40 >> 2) + 1],
        }),
        (_41.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(_40 + 24)),
        _41);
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
  function deserializeOptionBoxWithClause(pos) {
    return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0
      ? null
      : (function deserializeWithClause(pos) {
          return { attributes: deserializeVecImportAttribute(pos + 16) };
        })(int32[pos >> 2]);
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
  function deserializeOptionStr(pos) {
    return int32[pos >> 2] === 0 && int32[(pos >> 2) + 1] === 0 ? null : deserializeStr(pos);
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
  function deserializeOptionTSMappedTypeModifierOperator(pos) {
    return uint8[pos] === 255 ? null : deserializeTSMappedTypeModifierOperator(pos);
  }
  function deserializeVecError(pos) {
    let pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeError(pos);
      pos += 88;
    }
    return arr;
  }
  function deserializeVecErrorLabel(pos) {
    let pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeErrorLabel(pos);
      pos += 24;
    }
    return arr;
  }
  function deserializeVecStaticImport(pos) {
    let pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeStaticImport(pos);
      pos += 56;
    }
    return arr;
  }
  function deserializeVecStaticExport(pos) {
    let pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeStaticExport(pos);
      pos += 32;
    }
    return arr;
  }
  function deserializeVecDynamicImport(pos) {
    let pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeDynamicImport(pos);
      pos += 16;
    }
    return arr;
  }
  function deserializeVecSpan(pos) {
    let pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeSpan(pos);
      pos += 8;
    }
    return arr;
  }
  function deserializeVecImportEntry(pos) {
    let pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeImportEntry(pos);
      pos += 96;
    }
    return arr;
  }
  function deserializeVecExportEntry(pos) {
    let pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    let arr = Array(len);
    for (let i = 0; i < len; i++) {
      arr[i] = deserializeExportEntry(pos);
      pos += 144;
    }
    return arr;
  }
  return function deserializeWith(sourceTextInput, sourceStartPosInput, sourceByteLen) {
    var _42, _18;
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
    let data =
      ((_18 = int32[536870890]),
      {
        program: deserializeProgram(_18),
        comments: deserializeVecComment(_18 + 144),
        module:
          ((_42 = _18 + 168),
          {
            hasModuleSyntax: uint8[_42 + 96] === 1,
            staticImports: deserializeVecStaticImport(_42),
            staticExports: deserializeVecStaticExport(_42 + 24),
            dynamicImports: deserializeVecDynamicImport(_42 + 48),
            importMetas: deserializeVecSpan(_42 + 72),
          }),
        errors: deserializeVecError(_18 + 272),
      });
    resetBuffer();
    return data;
  };
}
