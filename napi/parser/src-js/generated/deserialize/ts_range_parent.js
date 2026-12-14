// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/raw_transfer.rs`.

let sourceText,
  sourceTextLatin,
  sourceStartPos = 0,
  firstNonAsciiPos = 0,
  lastNonAsciiCharEndPos = 0,
  parent = null;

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
    var _25, _26, _27, _0;
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      program = (parent = {
        type: "Program",
        body: null,
        sourceType: deserializeModuleKind(pos + 137),
        hashbang: null,
        start,
        end,
        range: [start, end],
        parent: null,
      });
    program.hashbang =
      ((_0 = pos + 56),
      int32[(_0 >> 2) + 4] === 0 && int32[(_0 >> 2) + 5] === 0
        ? null
        : ((_25 = _0),
          {
            type: "Hashbang",
            value: deserializeStr(_25 + 16),
            start: (_26 = int32[_25 >> 2]),
            end: (_27 = int32[(_25 >> 2) + 1]),
            range: [_26, _27],
            parent,
          }));
    let body = deserializeVecDirective(pos + 88);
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
    let start, end;
    return {
      type: "Identifier",
      decorators: [],
      name: deserializeStr(pos + 16),
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeIdentifierReference(pos) {
    let start, end;
    return {
      type: "Identifier",
      decorators: [],
      name: deserializeStr(pos + 16),
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeBindingIdentifier(pos) {
    let start, end;
    return {
      type: "Identifier",
      decorators: [],
      name: deserializeStr(pos + 16),
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeLabelIdentifier(pos) {
    let start, end;
    return {
      type: "Identifier",
      decorators: [],
      name: deserializeStr(pos + 16),
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeThisExpression(pos) {
    let start, end;
    return {
      type: "ThisExpression",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeArrayExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ArrayExpression",
        elements: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ObjectExpression",
        properties: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      });
    node.key = deserializePropertyKey(pos + 16);
    node.value = deserializeExpression(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeObjectMethodProperty(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TemplateLiteral",
        quasis: null,
        expressions: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.quasis = deserializeVecTemplateElement(pos + 16);
    node.expressions = deserializeVecExpression(pos + 40);
    parent = previousParent;
    return node;
  }
  function deserializeTaggedTemplateExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TaggedTemplateExpression",
        tag: null,
        typeArguments: null,
        quasi: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.tag = deserializeExpression(pos + 16);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    node.quasi = deserializeTemplateLiteral(pos + 40);
    parent = previousParent;
    return node;
  }
  function deserializeTemplateElement(pos) {
    var _28, _1;
    let tail = uint8[pos + 12] === 1,
      start = int32[pos >> 2] - 1,
      end = int32[(pos >> 2) + 1] + 2 - tail;
    return {
      type: "TemplateElement",
      value:
        ((_1 = pos + 16),
        {
          raw: deserializeStr(_1),
          cooked: ((_28 = _1 + 16), uint8[_28 + 12] === 2 ? null : deserializeJSStr(_28)),
        }),
      tail,
      start,
      end,
      range: [start, end],
      parent,
    };
  }
  function deserializeComputedMemberExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "MemberExpression",
        object: null,
        property: null,
        optional: uint8[pos + 12] === 1,
        computed: true,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.object = deserializeExpression(pos + 16);
    node.property = deserializeExpression(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeStaticMemberExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "MemberExpression",
        object: null,
        property: null,
        optional: uint8[pos + 12] === 1,
        computed: false,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.object = deserializeExpression(pos + 16);
    node.property = deserializeIdentifierName(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializePrivateFieldExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "MemberExpression",
        object: null,
        property: null,
        optional: uint8[pos + 12] === 1,
        computed: false,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.object = deserializeExpression(pos + 16);
    node.property = deserializePrivateIdentifier(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeCallExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "CallExpression",
        callee: null,
        typeArguments: null,
        arguments: null,
        optional: uint8[pos + 12] === 1,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.callee = deserializeExpression(pos + 16);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    node.arguments = deserializeVecArgument(pos + 40);
    parent = previousParent;
    return node;
  }
  function deserializeNewExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "NewExpression",
        callee: null,
        typeArguments: null,
        arguments: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.callee = deserializeExpression(pos + 16);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    node.arguments = deserializeVecArgument(pos + 40);
    parent = previousParent;
    return node;
  }
  function deserializeImportMeta(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "MetaProperty",
        meta: null,
        property: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      }),
      importStart = int32[pos >> 2],
      importEnd = int32[(pos >> 2) + 1] === 0 ? 0 : importStart + 6,
      importIdent = {
        type: "Identifier",
        decorators: [],
        name: "import",
        optional: false,
        typeAnnotation: null,
        start: importStart,
        end: importEnd,
        range: [importStart, importEnd],
        parent,
      },
      metaEnd = int32[(pos >> 2) + 1],
      metaStart = metaEnd === 0 ? 0 : metaEnd - 4,
      metaIdent = {
        type: "Identifier",
        decorators: [],
        name: "meta",
        optional: false,
        typeAnnotation: null,
        start: metaStart,
        end: metaEnd,
        range: [metaStart, metaEnd],
        parent,
      };
    node.meta = importIdent;
    node.property = metaIdent;
    parent = previousParent;
    return node;
  }
  function deserializeNewTarget(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "MetaProperty",
        meta: null,
        property: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      }),
      newStart = int32[pos >> 2],
      newEnd = int32[(pos >> 2) + 1] === 0 ? 0 : newStart + 3,
      newIdent = {
        type: "Identifier",
        decorators: [],
        name: "new",
        optional: false,
        typeAnnotation: null,
        start: newStart,
        end: newEnd,
        range: [newStart, newEnd],
        parent,
      },
      targetEnd = int32[(pos >> 2) + 1],
      targetStart = targetEnd === 0 ? 0 : targetEnd - 6,
      targetIdent = {
        type: "Identifier",
        decorators: [],
        name: "target",
        optional: false,
        typeAnnotation: null,
        start: targetStart,
        end: targetEnd,
        range: [targetStart, targetEnd],
        parent,
      };
    node.meta = newIdent;
    node.property = targetIdent;
    parent = previousParent;
    return node;
  }
  function deserializeSpreadElement(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "SpreadElement",
        argument: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "UpdateExpression",
        operator: deserializeUpdateOperator(pos + 12),
        prefix: uint8[pos + 13] === 1,
        argument: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.argument = deserializeSimpleAssignmentTarget(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeUnaryExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "UnaryExpression",
        operator: deserializeUnaryOperator(pos + 12),
        argument: null,
        prefix: true,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeBinaryExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "BinaryExpression",
        left: null,
        operator: deserializeBinaryOperator(pos + 12),
        right: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.left = deserializeExpression(pos + 16);
    node.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializePrivateInExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "BinaryExpression",
        left: null,
        operator: "in",
        right: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.left = deserializePrivateIdentifier(pos + 16);
    node.right = deserializeExpression(pos + 48);
    parent = previousParent;
    return node;
  }
  function deserializeLogicalExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "LogicalExpression",
        left: null,
        operator: deserializeLogicalOperator(pos + 12),
        right: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.left = deserializeExpression(pos + 16);
    node.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeConditionalExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ConditionalExpression",
        test: null,
        consequent: null,
        alternate: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.test = deserializeExpression(pos + 16);
    node.consequent = deserializeExpression(pos + 32);
    node.alternate = deserializeExpression(pos + 48);
    parent = previousParent;
    return node;
  }
  function deserializeAssignmentExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "AssignmentExpression",
        operator: deserializeAssignmentOperator(pos + 12),
        left: null,
        right: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ArrayPattern",
        decorators: [],
        elements: null,
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      }),
      elements = deserializeVecArrayAssignmentTargetElement(pos + 16),
      rest = deserializeOptionBoxAssignmentTargetRest(pos + 40);
    rest !== null && elements.push(rest);
    node.elements = elements;
    parent = previousParent;
    return node;
  }
  function deserializeObjectAssignmentTarget(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ObjectPattern",
        decorators: [],
        properties: null,
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      }),
      properties = deserializeVecAssignmentTargetProperty(pos + 16),
      rest = deserializeOptionBoxAssignmentTargetRest(pos + 40);
    rest !== null && properties.push(rest);
    node.properties = properties;
    parent = previousParent;
    return node;
  }
  function deserializeAssignmentTargetRest(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      });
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
      keyStart,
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
        parent,
      },
      init = deserializeOptionExpression(pos + 48);
    if (init !== null) {
      let left = value;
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
        parent,
      };
      left.parent = value;
      init.parent = value;
    }
    node.key = key;
    node.value = value;
    parent = previousParent;
    return node;
  }
  function deserializeAssignmentTargetPropertyProperty(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      });
    node.key = deserializePropertyKey(pos + 16);
    node.value = deserializeAssignmentTargetMaybeDefault(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeSequenceExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "SequenceExpression",
        expressions: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.expressions = deserializeVecExpression(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeSuper(pos) {
    let start, end;
    return {
      type: "Super",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeAwaitExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "AwaitExpression",
        argument: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeChainExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ChainExpression",
        expression: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    {
      let start,
        end,
        previousParent = parent;
      node = parent = {
        type: "ParenthesizedExpression",
        expression: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      };
      node.expression = deserializeExpression(pos + 16);
      parent = previousParent;
    }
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ExpressionStatement",
        expression: null,
        directive: deserializeStr(pos + 64),
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.expression = deserializeStringLiteral(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeBlockStatement(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "BlockStatement",
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "VariableDeclaration",
        kind: deserializeVariableDeclarationKind(pos + 12),
        declarations: null,
        declare: uint8[pos + 13] === 1,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "VariableDeclarator",
        id: null,
        init: null,
        definite: uint8[pos + 12] === 1,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      }),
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
    let start, end;
    return {
      type: "EmptyStatement",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeExpressionStatement(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ExpressionStatement",
        expression: null,
        directive: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeIfStatement(pos) {
    var _2;
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "IfStatement",
        test: null,
        consequent: null,
        alternate: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.test = deserializeExpression(pos + 16);
    node.consequent = deserializeStatement(pos + 32);
    node.alternate = ((_2 = pos + 48), uint8[_2] === 255 ? null : deserializeStatement(_2));
    parent = previousParent;
    return node;
  }
  function deserializeDoWhileStatement(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "DoWhileStatement",
        body: null,
        test: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.body = deserializeStatement(pos + 16);
    node.test = deserializeExpression(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeWhileStatement(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "WhileStatement",
        test: null,
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.test = deserializeExpression(pos + 16);
    node.body = deserializeStatement(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeForStatement(pos) {
    var _3;
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ForStatement",
        init: null,
        test: null,
        update: null,
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.init = ((_3 = pos + 16), uint8[_3] === 255 ? null : deserializeForStatementInit(_3));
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ForInStatement",
        left: null,
        right: null,
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ForOfStatement",
        await: uint8[pos + 64] === 1,
        left: null,
        right: null,
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.left = deserializeForStatementLeft(pos + 16);
    node.right = deserializeExpression(pos + 32);
    node.body = deserializeStatement(pos + 48);
    parent = previousParent;
    return node;
  }
  function deserializeContinueStatement(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ContinueStatement",
        label: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.label = deserializeOptionLabelIdentifier(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeBreakStatement(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "BreakStatement",
        label: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.label = deserializeOptionLabelIdentifier(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeReturnStatement(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ReturnStatement",
        argument: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.argument = deserializeOptionExpression(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeWithStatement(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "WithStatement",
        object: null,
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.object = deserializeExpression(pos + 16);
    node.body = deserializeStatement(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeSwitchStatement(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "SwitchStatement",
        discriminant: null,
        cases: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.discriminant = deserializeExpression(pos + 16);
    node.cases = deserializeVecSwitchCase(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeSwitchCase(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "SwitchCase",
        test: null,
        consequent: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.test = deserializeOptionExpression(pos + 16);
    node.consequent = deserializeVecStatement(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeLabeledStatement(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "LabeledStatement",
        label: null,
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.label = deserializeLabelIdentifier(pos + 16);
    node.body = deserializeStatement(pos + 48);
    parent = previousParent;
    return node;
  }
  function deserializeThrowStatement(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ThrowStatement",
        argument: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeTryStatement(pos) {
    var _4, _5;
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TryStatement",
        block: null,
        handler: null,
        finalizer: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    parent = previousParent;
    return node;
  }
  function deserializeCatchClause(pos) {
    var _6;
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "CatchClause",
        param: null,
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.param = ((_6 = pos + 16), uint8[_6 + 16] === 255 ? null : deserializeCatchParameter(_6));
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
    let start, end;
    return {
      type: "DebuggerStatement",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      });
    node.left = deserializeBindingPattern(pos + 16);
    node.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeObjectPattern(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ObjectPattern",
        decorators: [],
        properties: null,
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      }),
      properties = deserializeVecBindingProperty(pos + 16),
      rest = deserializeOptionBoxBindingRestElement(pos + 40);
    rest !== null && properties.push(rest);
    node.properties = properties;
    parent = previousParent;
    return node;
  }
  function deserializeBindingProperty(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      });
    node.key = deserializePropertyKey(pos + 16);
    node.value = deserializeBindingPattern(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeArrayPattern(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ArrayPattern",
        decorators: [],
        elements: null,
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      }),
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      });
    node.argument = deserializeBindingPattern(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeFunction(pos) {
    var _7;
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      }),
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
    let params = deserializeVecFormalParameter(pos + 16),
      restFieldPos32 = (pos >> 2) + 10;
    if (int32[restFieldPos32] !== 0 && int32[restFieldPos32 + 1] !== 0) {
      pos = int32[restFieldPos32];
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
  }
  function deserializeFormalParameter(pos) {
    let param,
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
          param = parent = {
            type: "AssignmentPattern",
            decorators: null,
            left: null,
            right: null,
            optional,
            typeAnnotation: null,
            start: (start = int32[pos >> 2]),
            end: (end = int32[(pos >> 2) + 1]),
            range: [start, end],
            parent: previousParent,
          };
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
        param = parent = {
          type: "TSParameterProperty",
          accessibility,
          decorators: null,
          override,
          parameter: null,
          readonly,
          static: false,
          start: (start = int32[pos >> 2]),
          end: (end = int32[(pos >> 2) + 1]),
          range: [start, end],
          parent: previousParent,
        };
        param.decorators = deserializeVecDecorator(pos + 16);
        if (hasInitializer) {
          let pattern = deserializeBindingPattern(pos + 40),
            initializer = deserializeOptionBoxExpression(pos + 64),
            assignStart,
            assignEnd,
            assignParam = (parent = {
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
            });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "BlockStatement",
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      });
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    node.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
    node.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    node.body = deserializeArrowFunctionBody(pos + 40);
    parent = previousParent;
    return node;
  }
  function deserializeYieldExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "YieldExpression",
        delegate: uint8[pos + 12] === 1,
        argument: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.argument = deserializeOptionExpression(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeClass(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      }),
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ClassBody",
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      });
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
    let start, end;
    return {
      type: "PrivateIdentifier",
      name: deserializeStr(pos + 16),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeStaticBlock(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "StaticBlock",
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      });
    node.decorators = deserializeVecDecorator(pos + 16);
    node.key = deserializePropertyKey(pos + 40);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
    node.value = deserializeOptionExpression(pos + 64);
    parent = previousParent;
    return node;
  }
  function deserializeImportExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ImportExpression",
        source: null,
        options: null,
        phase: deserializeOptionImportPhase(pos + 12),
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.source = deserializeExpression(pos + 16);
    node.options = deserializeOptionExpression(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeImportDeclaration(pos) {
    var _8;
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      }),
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ImportSpecifier",
        imported: null,
        local: null,
        importKind: deserializeImportOrExportKind(pos + 12),
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.imported = deserializeModuleExportName(pos + 16);
    node.local = deserializeBindingIdentifier(pos + 72);
    parent = previousParent;
    return node;
  }
  function deserializeImportDefaultSpecifier(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ImportDefaultSpecifier",
        local: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.local = deserializeBindingIdentifier(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeImportNamespaceSpecifier(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ImportNamespaceSpecifier",
        local: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.local = deserializeBindingIdentifier(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeImportAttribute(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ImportAttribute",
        key: null,
        value: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      }),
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      });
    node.specifiers = deserializeVecExportSpecifier(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeExportFromDeclaration(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      }),
      withClause = deserializeOptionBoxWithClause(pos + 88);
    node.specifiers = deserializeVecExportSpecifier(pos + 16);
    node.source = deserializeStringLiteral(pos + 40);
    node.attributes = withClause === null ? [] : withClause.attributes;
    parent = previousParent;
    return node;
  }
  function deserializeExportDefaultDeclaration(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ExportDefaultDeclaration",
        declaration: null,
        exportKind: "value",
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.declaration = deserializeExportDefaultDeclarationKind(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeExportAllDeclaration(pos) {
    var _9;
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ExportAllDeclaration",
        exported: null,
        source: null,
        attributes: null,
        exportKind: deserializeImportOrExportKind(pos + 12),
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      }),
      withClause = deserializeOptionBoxWithClause(pos + 120);
    node.exported = ((_9 = pos + 16), uint8[_9] === 255 ? null : deserializeModuleExportName(_9));
    node.source = deserializeStringLiteral(pos + 72);
    node.attributes = withClause === null ? [] : withClause.attributes;
    parent = previousParent;
    return node;
  }
  function deserializeExportSpecifier(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ExportSpecifier",
        local: null,
        exported: null,
        exportKind: deserializeImportOrExportKind(pos + 12),
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "V8IntrinsicExpression",
        name: null,
        arguments: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.name = deserializeIdentifierName(pos + 16);
    node.arguments = deserializeVecArgument(pos + 48);
    parent = previousParent;
    return node;
  }
  function deserializeBooleanLiteral(pos) {
    let value = uint8[pos + 12] === 1,
      start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      previousParent = parent,
      node = (parent = {
        type: "Literal",
        value,
        raw: null,
        start,
        end,
        range: [start, end],
        parent,
      });
    node.raw = start === 0 && end === 0 ? null : value + "";
    parent = previousParent;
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
      range: [start, end],
      parent,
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
      range: [start, end],
      parent,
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
      range: [start, end],
      parent,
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
      range: [start, end],
      parent,
    };
  }
  function deserializeRegExpLiteral(pos) {
    var _10;
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      previousParent = parent,
      node = (parent = {
        type: "Literal",
        value: null,
        raw:
          int32[(pos >> 2) + 12] === 0 && int32[(pos >> 2) + 13] === 0
            ? null
            : sourceText.slice(start, end),
        regex: null,
        start,
        end,
        range: [start, end],
        parent,
      }),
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
    parent = previousParent;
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
    var _11;
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "JSXElement",
        openingElement: null,
        children: null,
        closingElement: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      }),
      closingElement =
        ((_11 = pos + 48),
        int32[_11 >> 2] === 0 && int32[(_11 >> 2) + 1] === 0
          ? null
          : deserializeJSXClosingElement(int32[_11 >> 2])),
      openingElement = deserializeJSXOpeningElement(int32[(pos >> 2) + 4]);
    closingElement === null && (openingElement.selfClosing = true);
    node.openingElement = openingElement;
    node.children = deserializeVecJSXChild(pos + 24);
    node.closingElement = closingElement;
    parent = previousParent;
    return node;
  }
  function deserializeJSXOpeningElement(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "JSXOpeningElement",
        name: null,
        typeArguments: null,
        attributes: null,
        selfClosing: false,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.name = deserializeJSXElementName(pos + 16);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    node.attributes = deserializeVecJSXAttributeItem(pos + 40);
    parent = previousParent;
    return node;
  }
  function deserializeJSXClosingElement(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "JSXClosingElement",
        name: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.name = deserializeJSXElementName(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeJSXFragment(pos) {
    var _12, _13, _14, _15, _16, _17;
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "JSXFragment",
        openingFragment: null,
        children: null,
        closingFragment: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.openingFragment =
      ((_12 = pos + 16),
      {
        type: "JSXOpeningFragment",
        start: (_13 = int32[_12 >> 2]),
        end: (_14 = int32[(_12 >> 2) + 1]),
        range: [_13, _14],
        parent,
      });
    node.children = deserializeVecJSXChild(pos + 32);
    node.closingFragment =
      ((_15 = pos + 56),
      {
        type: "JSXClosingFragment",
        start: (_16 = int32[_15 >> 2]),
        end: (_17 = int32[(_15 >> 2) + 1]),
        range: [_16, _17],
        parent,
      });
    parent = previousParent;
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
          range: ident.range,
          parent,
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
          range: thisExpr.range,
          parent,
        };
      default:
        throw Error(`Unexpected discriminant ${uint8[pos]} for JSXElementName`);
    }
  }
  function deserializeJSXNamespacedName(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "JSXNamespacedName",
        namespace: null,
        name: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.namespace = deserializeJSXIdentifier(pos + 16);
    node.name = deserializeJSXIdentifier(pos + 48);
    parent = previousParent;
    return node;
  }
  function deserializeJSXMemberExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "JSXMemberExpression",
        object: null,
        property: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.object = deserializeJSXMemberExpressionObject(pos + 16);
    node.property = deserializeJSXIdentifier(pos + 32);
    parent = previousParent;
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
          range: ident.range,
          parent,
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
          range: thisExpr.range,
          parent,
        };
      default:
        throw Error(`Unexpected discriminant ${uint8[pos]} for JSXMemberExpressionObject`);
    }
  }
  function deserializeJSXExpressionContainer(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "JSXExpressionContainer",
        expression: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start, end;
    return {
      type: "JSXEmptyExpression",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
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
    var _18;
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "JSXAttribute",
        name: null,
        value: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.name = deserializeJSXAttributeName(pos + 16);
    node.value = ((_18 = pos + 32), uint8[_18] === 255 ? null : deserializeJSXAttributeValue(_18));
    parent = previousParent;
    return node;
  }
  function deserializeJSXSpreadAttribute(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "JSXSpreadAttribute",
        argument: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start, end;
    return {
      type: "JSXIdentifier",
      name: deserializeStr(pos + 16),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "JSXSpreadChild",
        expression: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.expression = deserializeExpression(pos + 16);
    parent = previousParent;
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
      range: [start, end],
      parent,
    };
  }
  function deserializeTSThisParameter(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "Identifier",
        decorators: [],
        name: "this",
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 24);
    parent = previousParent;
    return node;
  }
  function deserializeTSEnumDeclaration(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSEnumDeclaration",
        id: null,
        body: null,
        const: uint8[pos + 12] === 1,
        declare: uint8[pos + 13] === 1,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.id = deserializeBindingIdentifier(pos + 16);
    node.body = deserializeTSEnumBody(pos + 48);
    parent = previousParent;
    return node;
  }
  function deserializeTSEnumBody(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSEnumBody",
        members: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.members = deserializeVecTSEnumMember(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeTSEnumMember(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSEnumMember",
        id: null,
        initializer: null,
        computed: uint8[pos + 16] > 1,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSTypeAnnotation",
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeTSLiteralType(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSLiteralType",
        literal: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSConditionalType",
        checkType: null,
        extendsType: null,
        trueType: null,
        falseType: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.checkType = deserializeTSType(pos + 16);
    node.extendsType = deserializeTSType(pos + 32);
    node.trueType = deserializeTSType(pos + 48);
    node.falseType = deserializeTSType(pos + 64);
    parent = previousParent;
    return node;
  }
  function deserializeTSUnionType(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSUnionType",
        types: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.types = deserializeVecTSType(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeTSIntersectionType(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSIntersectionType",
        types: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.types = deserializeVecTSType(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeTSParenthesizedType(pos) {
    let node;
    {
      let start,
        end,
        previousParent = parent;
      node = parent = {
        type: "TSParenthesizedType",
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      };
      node.typeAnnotation = deserializeTSType(pos + 16);
      parent = previousParent;
    }
    return node;
  }
  function deserializeTSTypeOperator(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSTypeOperator",
        operator: deserializeTSTypeOperatorOperator(pos + 12),
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSArrayType",
        elementType: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.elementType = deserializeTSType(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeTSIndexedAccessType(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSIndexedAccessType",
        objectType: null,
        indexType: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.objectType = deserializeTSType(pos + 16);
    node.indexType = deserializeTSType(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeTSTupleType(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSTupleType",
        elementTypes: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.elementTypes = deserializeVecTSTupleElement(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeTSNamedTupleMember(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSNamedTupleMember",
        label: null,
        elementType: null,
        optional: uint8[pos + 12] === 1,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.label = deserializeIdentifierName(pos + 16);
    node.elementType = deserializeTSTupleElement(pos + 48);
    parent = previousParent;
    return node;
  }
  function deserializeTSOptionalType(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSOptionalType",
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeTSRestType(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSRestType",
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start, end;
    return {
      type: "TSAnyKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeTSStringKeyword(pos) {
    let start, end;
    return {
      type: "TSStringKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeTSBooleanKeyword(pos) {
    let start, end;
    return {
      type: "TSBooleanKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeTSNumberKeyword(pos) {
    let start, end;
    return {
      type: "TSNumberKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeTSNeverKeyword(pos) {
    let start, end;
    return {
      type: "TSNeverKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeTSIntrinsicKeyword(pos) {
    let start, end;
    return {
      type: "TSIntrinsicKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeTSUnknownKeyword(pos) {
    let start, end;
    return {
      type: "TSUnknownKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeTSNullKeyword(pos) {
    let start, end;
    return {
      type: "TSNullKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeTSUndefinedKeyword(pos) {
    let start, end;
    return {
      type: "TSUndefinedKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeTSVoidKeyword(pos) {
    let start, end;
    return {
      type: "TSVoidKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeTSSymbolKeyword(pos) {
    let start, end;
    return {
      type: "TSSymbolKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeTSThisType(pos) {
    let start, end;
    return {
      type: "TSThisType",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeTSObjectKeyword(pos) {
    let start, end;
    return {
      type: "TSObjectKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeTSBigIntKeyword(pos) {
    let start, end;
    return {
      type: "TSBigIntKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
    };
  }
  function deserializeTSTypeReference(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSTypeReference",
        typeName: null,
        typeArguments: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSQualifiedName",
        left: null,
        right: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.left = deserializeTSTypeName(pos + 16);
    node.right = deserializeIdentifierName(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeTSTypeParameterInstantiation(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSTypeParameterInstantiation",
        params: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.params = deserializeVecTSType(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeTSTypeParameter(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      });
    node.name = deserializeBindingIdentifier(pos + 16);
    node.constraint = deserializeOptionTSType(pos + 48);
    node.default = deserializeOptionTSType(pos + 64);
    parent = previousParent;
    return node;
  }
  function deserializeTSTypeParameterDeclaration(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSTypeParameterDeclaration",
        params: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.params = deserializeVecTSTypeParameter(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeTSTypeAliasDeclaration(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSTypeAliasDeclaration",
        id: null,
        typeParameters: null,
        typeAnnotation: null,
        declare: uint8[pos + 72] === 1,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSClassImplements",
        expression: null,
        typeArguments: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      }),
      expression = deserializeTSTypeName(pos + 16);
    if (expression.type === "TSQualifiedName") {
      let object = expression.left,
        { right } = expression,
        start,
        end,
        previous = (expression = {
          type: "MemberExpression",
          object,
          property: right,
          optional: false,
          computed: false,
          start: (start = expression.start),
          end: (end = expression.end),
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
    node.expression = expression;
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeTSInterfaceDeclaration(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      });
    node.id = deserializeBindingIdentifier(pos + 16);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 48);
    node.extends = deserializeVecTSInterfaceHeritage(pos + 56);
    node.body = deserializeTSInterfaceBody(int32[(pos >> 2) + 20]);
    parent = previousParent;
    return node;
  }
  function deserializeTSInterfaceBody(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSInterfaceBody",
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.body = deserializeVecTSSignature(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeTSPropertySignature(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      });
    node.parameters = [deserializeTSIndexSignatureName(pos + 16)];
    node.typeAnnotation = deserializeTSTypeAnnotation(int32[(pos >> 2) + 14]);
    parent = previousParent;
    return node;
  }
  function deserializeTSCallSignatureDeclaration(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSCallSignatureDeclaration",
        typeParameters: null,
        params: null,
        returnType: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      }),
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      }),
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSConstructSignatureDeclaration",
        typeParameters: null,
        params: null,
        returnType: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    node.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
    node.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeTSIndexSignatureName(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "Identifier",
        decorators: [],
        name: deserializeStr(pos + 16),
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.typeAnnotation = deserializeTSTypeAnnotation(int32[(pos >> 2) + 8]);
    parent = previousParent;
    return node;
  }
  function deserializeTSInterfaceHeritage(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSInterfaceHeritage",
        expression: null,
        typeArguments: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      }),
      expression = deserializeTSTypeName(pos + 16);
    if (expression.type === "TSQualifiedName") {
      let object = expression.left,
        { right } = expression,
        start,
        end,
        previous = (expression = {
          type: "MemberExpression",
          object,
          property: right,
          optional: false,
          computed: false,
          start: (start = expression.start),
          end: (end = expression.end),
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
    node.expression = expression;
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeTSTypePredicate(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSTypePredicate",
        parameterName: null,
        asserts: uint8[pos + 12] === 1,
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    var _19;
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      declare = uint8[pos + 80] === 1,
      previousParent = parent,
      withClause = deserializeOptionBoxWithClause(pos + 64),
      body =
        ((_19 = pos + 72),
        int32[_19 >> 2] === 0 && int32[(_19 >> 2) + 1] === 0
          ? null
          : deserializeTSModuleBlock(int32[_19 >> 2])),
      node = (parent = {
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
      });
    node.id = deserializeStringLiteral(pos + 16);
    if (withClause !== null) for (let attribute of withClause.attributes) attribute.parent = node;
    body !== null && (body.parent = node);
    parent = previousParent;
    return node;
  }
  function deserializeTSNamespaceDeclaration(pos) {
    let kind = deserializeTSNamespaceDeclarationKind(pos + 64),
      start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      declare = uint8[pos + 65] === 1,
      previousParent = parent,
      body = deserializeTSNamespaceDeclarationBody(pos + 48),
      node = (parent = {
        type: "TSModuleDeclaration",
        id: null,
        body,
        kind,
        declare,
        global: false,
        start,
        end,
        range: [start, end],
        parent,
      }),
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
              {
                type: "TSQualifiedName",
                left: id,
                right: innerId,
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
            {
              type: "TSQualifiedName",
              left: id,
              right,
              start,
              end: (end = right.end),
              range: [start, end],
              parent: innerId,
            };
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      }),
      keywordStart,
      keywordEnd;
    node.id = {
      type: "Identifier",
      decorators: [],
      name: "global",
      optional: false,
      typeAnnotation: null,
      start: (keywordStart = int32[(pos >> 2) + 4]),
      end: (keywordEnd = int32[(pos >> 2) + 5]),
      range: [keywordStart, keywordEnd],
      parent,
    };
    node.body = deserializeTSModuleBlock(pos + 24);
    parent = previousParent;
    return node;
  }
  function deserializeTSModuleBlock(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSModuleBlock",
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.body =
      int32[(pos >> 2) + 6] === 0
        ? deserializeVecStatement(pos + 40)
        : deserializeVecStatement(pos + 40, deserializeVecDirective(pos + 16));
    parent = previousParent;
    return node;
  }
  function deserializeTSTypeLiteral(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSTypeLiteral",
        members: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.members = deserializeVecTSSignature(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeTSInferType(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSInferType",
        typeParameter: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.typeParameter = deserializeTSTypeParameter(int32[(pos >> 2) + 4]);
    parent = previousParent;
    return node;
  }
  function deserializeTSTypeQuery(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSTypeQuery",
        exprName: null,
        typeArguments: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    var _20, _21;
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSImportType",
        source: null,
        options: null,
        qualifier: null,
        typeArguments: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.source = deserializeStringLiteral(pos + 16);
    node.options =
      ((_20 = pos + 64),
      int32[_20 >> 2] === 0 && int32[(_20 >> 2) + 1] === 0
        ? null
        : deserializeObjectExpression(int32[_20 >> 2]));
    node.qualifier =
      ((_21 = pos + 72), uint8[_21] === 2 ? null : deserializeTSImportTypeQualifier(_21));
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSQualifiedName",
        left: null,
        right: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.left = deserializeTSImportTypeQualifier(pos + 16);
    node.right = deserializeIdentifierName(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeTSFunctionType(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSFunctionType",
        typeParameters: null,
        params: null,
        returnType: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      }),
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSConstructorType",
        abstract: uint8[pos + 40] === 1,
        typeParameters: null,
        params: null,
        returnType: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    node.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
    node.returnType = deserializeTSTypeAnnotation(int32[(pos >> 2) + 8]);
    parent = previousParent;
    return node;
  }
  function deserializeTSMappedType(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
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
      }),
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSTemplateLiteralType",
        quasis: null,
        types: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.quasis = deserializeVecTemplateElement(pos + 16);
    node.types = deserializeVecTSType(pos + 40);
    parent = previousParent;
    return node;
  }
  function deserializeTSAsExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSAsExpression",
        expression: null,
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.expression = deserializeExpression(pos + 16);
    node.typeAnnotation = deserializeTSType(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeTSSatisfiesExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSSatisfiesExpression",
        expression: null,
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.expression = deserializeExpression(pos + 16);
    node.typeAnnotation = deserializeTSType(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeTSTypeAssertion(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSTypeAssertion",
        typeAnnotation: null,
        expression: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.typeAnnotation = deserializeTSType(pos + 16);
    node.expression = deserializeExpression(pos + 32);
    parent = previousParent;
    return node;
  }
  function deserializeTSImportEqualsDeclaration(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSImportEqualsDeclaration",
        id: null,
        moduleReference: null,
        importKind: deserializeImportOrExportKind(pos + 12),
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSExternalModuleReference",
        expression: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.expression = deserializeStringLiteral(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeTSNonNullExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSNonNullExpression",
        expression: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeDecorator(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "Decorator",
        expression: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeTSExportAssignment(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSExportAssignment",
        expression: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeTSNamespaceExportDeclaration(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSNamespaceExportDeclaration",
        id: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.id = deserializeIdentifierName(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeTSInstantiationExpression(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSInstantiationExpression",
        expression: null,
        typeArguments: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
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
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSJSDocNullableType",
        typeAnnotation: null,
        postfix: uint8[pos + 12] === 1,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeJSDocNonNullableType(pos) {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSJSDocNonNullableType",
        typeAnnotation: null,
        postfix: uint8[pos + 12] === 1,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        parent,
      });
    node.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return node;
  }
  function deserializeJSDocUnknownType(pos) {
    let start, end;
    return {
      type: "TSJSDocUnknownType",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      parent,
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
      range: [start, end],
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
    let start, end;
    return {
      value: deserializeStr(pos + 8),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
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
          range: nameSpan.range,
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
        throw Error(`Unexpected discriminant ${uint8[pos]} for ImportImportName`);
    }
  }
  function deserializeExportEntry(pos) {
    var _22;
    let start, end;
    return {
      moduleRequest:
        ((_22 = pos + 16),
        int32[(_22 >> 2) + 2] === 0 && int32[(_22 >> 2) + 3] === 0
          ? null
          : deserializeNameSpan(_22)),
      importName: deserializeExportImportName(pos + 40),
      exportName: deserializeExportExportName(pos + 72),
      localName: deserializeExportLocalName(pos + 104),
      isType: uint8[pos + 136] === 1,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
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
          range: nameSpan.range,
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
          range: nameSpan.range,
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
        throw Error(`Unexpected discriminant ${uint8[pos]} for ExportLocalName`);
    }
  }
  function deserializeDynamicImport(pos) {
    let start, end;
    return {
      moduleRequest: deserializeSpan(pos + 8),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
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
    var _29, _23;
    return {
      severity: deserializeErrorSeverity(pos + 80),
      message: deserializeStr(pos),
      labels: deserializeVecErrorLabel(pos + 16),
      helpMessage: deserializeOptionStr(pos + 40),
      codeframe: deserializeStr(pos + 56),
      code:
        ((_23 = pos + 72),
        int32[_23 >> 2] === 0 && int32[(_23 >> 2) + 1] === 0
          ? null
          : ((_29 = int32[_23 >> 2]),
            {
              scope: deserializeOptionStr(_29),
              name: deserializeOptionStr(_29 + 16),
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
    let start, end;
    return {
      message: deserializeOptionStr(pos + 8),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
    };
  }
  function deserializeStaticImport(pos) {
    let start, end;
    return {
      moduleRequest: deserializeNameSpan(pos + 8),
      entries: deserializeVecImportEntry(pos + 32),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
    };
  }
  function deserializeStaticExport(pos) {
    let start, end;
    return {
      entries: deserializeVecExportEntry(pos + 8),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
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
    var _30, _24;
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
      ((_24 = int32[536870890]),
      {
        program: deserializeProgram(_24),
        comments: deserializeVecComment(_24 + 144),
        module:
          ((_30 = _24 + 168),
          {
            hasModuleSyntax: uint8[_30 + 96] === 1,
            staticImports: deserializeVecStaticImport(_30),
            staticExports: deserializeVecStaticExport(_30 + 24),
            dynamicImports: deserializeVecDynamicImport(_30 + 48),
            importMetas: deserializeVecSpan(_30 + 72),
          }),
        errors: deserializeVecError(_24 + 272),
      });
    resetBuffer();
    return data;
  };
}
