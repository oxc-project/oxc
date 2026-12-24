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
import { mergeComments } from "../../comments.js";

let links,
  heads,
  commentPtr,
  remaining,
  elisions = null;

const placements = ["leading", "trailing", "dangling"],
  emptyGroup = () => ({
    leading: [],
    trailing: [],
    dangling: [],
  }),
  // Parser IDs index directly into the table built by Rust. Read the
  // comment only on a hit. Clear the head for repeated shorthand IDs.
  takeComments = (id, dangling = false) => {
    if (!remaining || !id) return null;
    let link = int32[heads + id];
    if (!link) return null;
    int32[heads + id] = 0;
    let group = emptyGroup();
    do {
      let i = link - 1,
        pos = commentPtr + i * 24;
      group[dangling ? "dangling" : placements[uint8[pos + 16]]].push(deserializeNodeComment(pos));
      link = int32[links + i];
      int32[links + i] = -1;
      remaining--;
    } while (link);
    return group;
  },
  addElision = (id) => {
    let group = takeComments(id, true);
    if (group) {
      if (!elisions) elisions = group;
      else for (let comment of group.dangling) elisions.dangling.push(comment);
    }
  },
  // The program owns ID zero. Synthetic identifiers also use zero, so
  // consume it here, along with comments on owners omitted by ESTree.
  programComments = () => {
    if (!remaining) return null;
    let group = emptyGroup();
    for (let i = 0; i < heads - links; i++) {
      if (int32[links + i] === -1) continue;
      let pos = commentPtr + i * 24;
      group[
        uint8[pos + 20] === 12
          ? "leading"
          : int32[(pos + 12) >> 2] === -1
            ? placements[uint8[pos + 16]]
            : "dangling"
      ].push(deserializeNodeComment(pos));
    }
    return group;
  },
  { fromCharCode } = String,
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
    elisions = null;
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
    let pos = int32[536870890];
    {
      let pos32 = pos >> 2;
      remaining = int32[pos32 + 40];
      commentPtr = int32[pos32 + 38];
      links = int32[pos32 + 76] >> 2;
      heads = links + remaining;
    }
    let data = deserialize(pos);
    resetBuffer();
    return data;
  },
  deserializeProgram = (pos) => {
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      program = (parent = {
        type: "Program",
        body: null,
        sourceType: deserializeModuleKind(pos + 145),
        hashbang: null,
        start,
        end,
        range: [start, end],
        parent: null,
      });
    program.hashbang = deserializeOptionHashbang(pos + 56);
    let body = deserializeVecDirective(pos + 88);
    program.body = deserializeVecStatement(pos + 112, body);
    parent = null;
    program.comment = programComments();
    return program;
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
    let start,
      end,
      nameStrPos = int32[(pos >> 2) + 4],
      nameStrLen = int32[(pos >> 2) + 6];
    return {
      type: "Identifier",
      decorators: [],
      name:
        nameStrPos >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(nameStrPos - sourceStartPos, nameStrLen)
          : deserializeStrSlow(nameStrPos, nameStrLen),
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeIdentifierReference = (pos) => {
    let start,
      end,
      nameStrPos = int32[(pos >> 2) + 4],
      nameStrLen = int32[(pos >> 2) + 6];
    return {
      type: "Identifier",
      decorators: [],
      name:
        nameStrPos >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(nameStrPos - sourceStartPos, nameStrLen)
          : deserializeStrSlow(nameStrPos, nameStrLen),
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeBindingIdentifier = (pos) => {
    let start,
      end,
      nameStrPos = int32[(pos >> 2) + 4],
      nameStrLen = int32[(pos >> 2) + 6];
    return {
      type: "Identifier",
      decorators: [],
      name:
        nameStrPos >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(nameStrPos - sourceStartPos, nameStrLen)
          : deserializeStrSlow(nameStrPos, nameStrLen),
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeLabelIdentifier = (pos) => {
    let start,
      end,
      nameStrPos = int32[(pos >> 2) + 4],
      nameStrLen = int32[(pos >> 2) + 6];
    return {
      type: "Identifier",
      decorators: [],
      name:
        nameStrPos >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(nameStrPos - sourceStartPos, nameStrLen)
          : deserializeStrSlow(nameStrPos, nameStrLen),
      optional: false,
      typeAnnotation: null,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeThisExpression = (pos) => {
    let start, end;
    return {
      type: "ThisExpression",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeArrayExpression = (pos) => {
    let start,
      end,
      previousElisions = elisions;
    elisions = null;
    let previousParent = parent,
      node = (parent = {
        type: "ArrayExpression",
        elements: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.elements = deserializeVecArrayExpressionElement(pos + 16);
    node.comment = mergeComments(node.comment, elisions);
    elisions = previousElisions;
    parent = previousParent;
    return node;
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
      case 65:
        return deserializeElision(payloadPos);
      default:
        return null;
    }
  },
  deserializeElision = (pos) => {
    addElision(~int32[(pos >> 2) + 2]);
    return null;
  },
  deserializeObjectExpression = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ObjectExpression",
        properties: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.properties = deserializeVecObjectPropertyKind(pos + 16);
    parent = previousParent;
    return node;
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.key = deserializePropertyKey(pos + 16);
    node.value = deserializeExpression(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeObjectMethodProperty = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.key = deserializePropertyKey(pos + 16);
    node.value = deserializeFunction(int32[(pos >> 2) + 8]);
    parent = previousParent;
    return node;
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
      previousParent = parent,
      node = (parent = {
        type: "TemplateLiteral",
        quasis: null,
        expressions: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.quasis = deserializeVecTemplateElement(pos + 16);
    node.expressions = deserializeVecExpression(pos + 40);
    parent = previousParent;
    return node;
  },
  deserializeTaggedTemplateExpression = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.tag = deserializeExpression(pos + 16);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    node.quasi = deserializeTemplateLiteral(pos + 40);
    parent = previousParent;
    return node;
  },
  deserializeTemplateElement = (pos) => {
    let tail = uint8[pos + 12] === 1,
      start = int32[pos >> 2] - 1,
      end = int32[(pos >> 2) + 1] + 2 - tail,
      result = {
        type: "TemplateElement",
        value: deserializeTemplateElementValue(pos + 16),
        tail,
        start,
        end,
        range: [start, end],
        parent,
      };
    result.comment = takeComments(~int32[(pos >> 2) + 2]);
    return result;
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.object = deserializeExpression(pos + 16);
    node.property = deserializeExpression(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeStaticMemberExpression = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.object = deserializeExpression(pos + 16);
    node.property = deserializeIdentifierName(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializePrivateFieldExpression = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.object = deserializeExpression(pos + 16);
    node.property = deserializePrivateIdentifier(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeCallExpression = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.callee = deserializeExpression(pos + 16);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    node.arguments = deserializeVecArgument(pos + 40);
    parent = previousParent;
    return node;
  },
  deserializeNewExpression = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.callee = deserializeExpression(pos + 16);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    node.arguments = deserializeVecArgument(pos + 40);
    parent = previousParent;
    return node;
  },
  deserializeImportMeta = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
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
        comment: null,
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
        comment: null,
        parent,
      };
    node.meta = importIdent;
    node.property = metaIdent;
    parent = previousParent;
    return node;
  },
  deserializeNewTarget = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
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
        comment: null,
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
        comment: null,
        parent,
      };
    node.meta = newIdent;
    node.property = targetIdent;
    parent = previousParent;
    return node;
  },
  deserializeSpreadElement = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "SpreadElement",
        argument: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return node;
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
      previousParent = parent,
      node = (parent = {
        type: "UpdateExpression",
        operator: deserializeUpdateOperator(pos + 12),
        prefix: uint8[pos + 13] === 1,
        argument: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.argument = deserializeSimpleAssignmentTarget(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeUnaryExpression = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeBinaryExpression = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.left = deserializeExpression(pos + 16);
    node.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializePrivateInExpression = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.left = deserializePrivateIdentifier(pos + 16);
    node.right = deserializeExpression(pos + 48);
    parent = previousParent;
    return node;
  },
  deserializeLogicalExpression = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.left = deserializeExpression(pos + 16);
    node.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeConditionalExpression = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.test = deserializeExpression(pos + 16);
    node.consequent = deserializeExpression(pos + 32);
    node.alternate = deserializeExpression(pos + 48);
    parent = previousParent;
    return node;
  },
  deserializeAssignmentExpression = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.left = deserializeAssignmentTarget(pos + 16);
    node.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return node;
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
      previousElisions = elisions;
    elisions = null;
    let previousParent = parent,
      node = (parent = {
        type: "ArrayPattern",
        decorators: [],
        elements: null,
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      }),
      elements = deserializeVecArrayAssignmentTargetElement(pos + 16),
      rest = deserializeOptionBoxAssignmentTargetRest(pos + 40);
    rest !== null && elements.push(rest);
    node.elements = elements;
    node.comment = mergeComments(node.comment, elisions);
    elisions = previousElisions;
    parent = previousParent;
    return node;
  },
  deserializeObjectAssignmentTarget = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      }),
      properties = deserializeVecAssignmentTargetProperty(pos + 16),
      rest = deserializeOptionBoxAssignmentTargetRest(pos + 40);
    rest !== null && properties.push(rest);
    node.properties = properties;
    parent = previousParent;
    return node;
  },
  deserializeAssignmentTargetRest = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.argument = deserializeAssignmentTarget(pos + 16);
    parent = previousParent;
    return node;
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
      case 65:
        return deserializeElision(payloadPos);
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.left = deserializeAssignmentTarget(pos + 16);
    node.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return node;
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      }),
      key = deserializeIdentifierReference(pos + 16),
      // Clone `key`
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
        comment: null,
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
        comment: null,
        parent,
      };
      left.parent = value;
      init.parent = value;
    }
    node.key = key;
    node.value = value;
    parent = previousParent;
    return node;
  },
  deserializeAssignmentTargetPropertyProperty = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.key = deserializePropertyKey(pos + 16);
    node.value = deserializeAssignmentTargetMaybeDefault(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeSequenceExpression = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "SequenceExpression",
        expressions: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.expressions = deserializeVecExpression(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeSuper = (pos) => {
    let start, end;
    return {
      type: "Super",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeAwaitExpression = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "AwaitExpression",
        argument: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeChainExpression = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ChainExpression",
        expression: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.expression = deserializeChainElement(pos + 16);
    parent = previousParent;
    return node;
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
    let result = node;
    result.comment = takeComments(~int32[(pos >> 2) + 2]);
    return result;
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
    let start,
      end,
      directiveStrPos = int32[(pos >> 2) + 16],
      directiveStrLen = int32[(pos >> 2) + 18],
      previousParent = parent,
      node = (parent = {
        type: "ExpressionStatement",
        expression: null,
        directive:
          directiveStrPos >= lastNonAsciiCharEndPos
            ? sourceTextLatin.substr(directiveStrPos - sourceStartPos, directiveStrLen)
            : deserializeStrSlow(directiveStrPos, directiveStrLen),
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.expression = deserializeStringLiteral(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeHashbang = (pos) => {
    let start,
      end,
      valueStrPos = int32[(pos >> 2) + 4],
      valueStrLen = int32[(pos >> 2) + 6];
    return {
      type: "Hashbang",
      value:
        valueStrPos >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(valueStrPos - sourceStartPos, valueStrLen)
          : deserializeStrSlow(valueStrPos, valueStrLen),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeBlockStatement = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "BlockStatement",
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.body = deserializeVecStatement(pos + 16);
    parent = previousParent;
    return node;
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
      previousParent = parent,
      node = (parent = {
        type: "VariableDeclaration",
        kind: deserializeVariableDeclarationKind(pos + 12),
        declarations: null,
        declare: uint8[pos + 13] === 1,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.declarations = deserializeVecVariableDeclarator(pos + 16);
    parent = previousParent;
    return node;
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
      previousParent = parent,
      node = (parent = {
        type: "VariableDeclarator",
        id: null,
        init: null,
        definite: uint8[pos + 12] === 1,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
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
  },
  deserializeEmptyStatement = (pos) => {
    let start, end;
    return {
      type: "EmptyStatement",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeExpressionStatement = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeIfStatement = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.test = deserializeExpression(pos + 16);
    node.consequent = deserializeStatement(pos + 32);
    node.alternate = deserializeOptionStatement(pos + 48);
    parent = previousParent;
    return node;
  },
  deserializeDoWhileStatement = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.body = deserializeStatement(pos + 16);
    node.test = deserializeExpression(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeWhileStatement = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.test = deserializeExpression(pos + 16);
    node.body = deserializeStatement(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeForStatement = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.init = deserializeOptionForStatementInit(pos + 16);
    node.test = deserializeOptionExpression(pos + 32);
    node.update = deserializeOptionExpression(pos + 48);
    node.body = deserializeStatement(pos + 64);
    parent = previousParent;
    return node;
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
      previousParent = parent,
      node = (parent = {
        type: "ForInStatement",
        left: null,
        right: null,
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.left = deserializeForStatementLeft(pos + 16);
    node.right = deserializeExpression(pos + 32);
    node.body = deserializeStatement(pos + 48);
    parent = previousParent;
    return node;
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.left = deserializeForStatementLeft(pos + 16);
    node.right = deserializeExpression(pos + 32);
    node.body = deserializeStatement(pos + 48);
    parent = previousParent;
    return node;
  },
  deserializeContinueStatement = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ContinueStatement",
        label: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.label = deserializeOptionLabelIdentifier(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeBreakStatement = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "BreakStatement",
        label: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.label = deserializeOptionLabelIdentifier(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeReturnStatement = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ReturnStatement",
        argument: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.argument = deserializeOptionExpression(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeWithStatement = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.object = deserializeExpression(pos + 16);
    node.body = deserializeStatement(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeSwitchStatement = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.discriminant = deserializeExpression(pos + 16);
    node.cases = deserializeVecSwitchCase(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeSwitchCase = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.test = deserializeOptionExpression(pos + 16);
    node.consequent = deserializeVecStatement(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeLabeledStatement = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.label = deserializeLabelIdentifier(pos + 16);
    node.body = deserializeStatement(pos + 48);
    parent = previousParent;
    return node;
  },
  deserializeThrowStatement = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ThrowStatement",
        argument: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeTryStatement = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.block = deserializeBlockStatement(int32[(pos >> 2) + 4]);
    node.handler = deserializeOptionBoxCatchClause(pos + 24);
    node.finalizer = deserializeOptionBoxBlockStatement(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeCatchClause = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.param = deserializeOptionCatchParameter(pos + 16);
    node.body = deserializeBlockStatement(int32[(pos >> 2) + 14]);
    parent = previousParent;
    return node;
  },
  deserializeCatchParameter = (pos) => {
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
    pattern.comment = mergeComments(pattern.comment, takeComments(~int32[(pos >> 2) + 2]));
    return pattern;
  },
  deserializeDebuggerStatement = (pos) => {
    let start, end;
    return {
      type: "DebuggerStatement",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.left = deserializeBindingPattern(pos + 16);
    node.right = deserializeExpression(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeObjectPattern = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      }),
      properties = deserializeVecBindingProperty(pos + 16),
      rest = deserializeOptionBoxBindingRestElement(pos + 40);
    rest !== null && properties.push(rest);
    node.properties = properties;
    parent = previousParent;
    return node;
  },
  deserializeBindingProperty = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.key = deserializePropertyKey(pos + 16);
    node.value = deserializeBindingPattern(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeArrayPattern = (pos) => {
    let start,
      end,
      previousElisions = elisions;
    elisions = null;
    let previousParent = parent,
      node = (parent = {
        type: "ArrayPattern",
        decorators: [],
        elements: null,
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      }),
      elements = deserializeVecArrayPatternElement(pos + 16),
      rest = deserializeOptionBoxBindingRestElement(pos + 40);
    rest !== null && elements.push(rest);
    node.elements = elements;
    node.comment = mergeComments(node.comment, elisions);
    elisions = previousElisions;
    parent = previousParent;
    return node;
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
      case 65:
        return deserializeElision(payloadPos);
      default:
        return null;
    }
  },
  deserializeBindingRestElement = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.argument = deserializeBindingPattern(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeFunction = (pos) => {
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
        comment: mergeComments(
          takeComments(~int32[(pos >> 2) + 2]),
          takeComments(~int32[(int32[(pos >> 2) + 16] + 8) >> 2], true),
        ),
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
    node.body = deserializeOptionBoxFunctionBody(pos + 80);
    parent = previousParent;
    return node;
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
      rest.comment = mergeComments(
        takeComments(~int32[(pos >> 2) + 2]),
        takeComments(~int32[(pos >> 2) + 12]),
      );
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
    let param,
      previousParent = parent,
      hasInitializer = int32[(pos >> 2) + 16] !== 0;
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
          assignParam.comment = null;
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
    let result = param;
    result.comment = mergeComments(result.comment, takeComments(~int32[(pos >> 2) + 2]));
    return result;
  },
  deserializeFunctionBody = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "BlockStatement",
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.body =
      int32[(pos >> 2) + 6] === 0
        ? deserializeVecStatement(pos + 40)
        : deserializeVecStatement(pos + 40, deserializeVecDirective(pos + 16));
    parent = previousParent;
    return node;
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
        comment: mergeComments(
          takeComments(~int32[(pos >> 2) + 2]),
          takeComments(~int32[(int32[(pos >> 2) + 6] + 8) >> 2], true),
        ),
        parent,
      });
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    node.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
    node.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    node.body = deserializeArrowFunctionBody(pos + 40);
    parent = previousParent;
    return node;
  },
  deserializeYieldExpression = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.argument = deserializeOptionExpression(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeClass = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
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
      previousParent = parent,
      node = (parent = {
        type: "ClassBody",
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.body = deserializeVecClassElement(pos + 16);
    parent = previousParent;
    return node;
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.decorators = deserializeVecDecorator(pos + 16);
    node.key = deserializePropertyKey(pos + 40);
    node.value = deserializeFunction(int32[(pos >> 2) + 14]);
    parent = previousParent;
    return node;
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.decorators = deserializeVecDecorator(pos + 16);
    node.key = deserializePropertyKey(pos + 40);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
    node.value = deserializeOptionExpression(pos + 64);
    parent = previousParent;
    return node;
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
    let start,
      end,
      nameStrPos = int32[(pos >> 2) + 4],
      nameStrLen = int32[(pos >> 2) + 6];
    return {
      type: "PrivateIdentifier",
      name:
        nameStrPos >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(nameStrPos - sourceStartPos, nameStrLen)
          : deserializeStrSlow(nameStrPos, nameStrLen),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeStaticBlock = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "StaticBlock",
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.body = deserializeVecStatement(pos + 16);
    parent = previousParent;
    return node;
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.decorators = deserializeVecDecorator(pos + 16);
    node.key = deserializePropertyKey(pos + 40);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 56);
    node.value = deserializeOptionExpression(pos + 64);
    parent = previousParent;
    return node;
  },
  deserializeImportExpression = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.source = deserializeExpression(pos + 16);
    node.options = deserializeOptionExpression(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeImportDeclaration = (pos) => {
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
        comment: mergeComments(
          takeComments(~int32[(pos >> 2) + 2]),
          int32[(pos >> 2) + 22] === 0
            ? null
            : takeComments(~int32[(int32[(pos >> 2) + 22] + 8) >> 2], true),
        ),
        parent,
      }),
      specifiers = deserializeOptionVecImportDeclarationSpecifier(pos + 16);
    specifiers === null && (specifiers = []);
    let withClause = deserializeOptionBoxWithClause(pos + 88);
    node.specifiers = specifiers;
    node.source = deserializeStringLiteral(pos + 40);
    node.attributes = withClause === null ? [] : withClause.attributes;
    parent = previousParent;
    return node;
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
      previousParent = parent,
      node = (parent = {
        type: "ImportSpecifier",
        imported: null,
        local: null,
        importKind: deserializeImportOrExportKind(pos + 12),
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.imported = deserializeModuleExportName(pos + 16);
    node.local = deserializeBindingIdentifier(pos + 72);
    parent = previousParent;
    return node;
  },
  deserializeImportDefaultSpecifier = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ImportDefaultSpecifier",
        local: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.local = deserializeBindingIdentifier(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeImportNamespaceSpecifier = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "ImportNamespaceSpecifier",
        local: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.local = deserializeBindingIdentifier(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeWithClause = (pos) => ({ attributes: deserializeVecImportAttribute(pos + 16) }),
  deserializeImportAttribute = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.key = deserializeImportAttributeKey(pos + 16);
    node.value = deserializeStringLiteral(pos + 72);
    parent = previousParent;
    return node;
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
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
  },
  deserializeExportNamedDeclaration = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.specifiers = deserializeVecExportSpecifier(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeExportFromDeclaration = (pos) => {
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
        comment: mergeComments(
          takeComments(~int32[(pos >> 2) + 2]),
          int32[(pos >> 2) + 22] === 0
            ? null
            : takeComments(~int32[(int32[(pos >> 2) + 22] + 8) >> 2], true),
        ),
        parent,
      }),
      withClause = deserializeOptionBoxWithClause(pos + 88);
    node.specifiers = deserializeVecExportSpecifier(pos + 16);
    node.source = deserializeStringLiteral(pos + 40);
    node.attributes = withClause === null ? [] : withClause.attributes;
    parent = previousParent;
    return node;
  },
  deserializeExportDefaultDeclaration = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.declaration = deserializeExportDefaultDeclarationKind(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeExportAllDeclaration = (pos) => {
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
        comment: mergeComments(
          takeComments(~int32[(pos >> 2) + 2]),
          int32[(pos >> 2) + 30] === 0
            ? null
            : takeComments(~int32[(int32[(pos >> 2) + 30] + 8) >> 2], true),
        ),
        parent,
      }),
      withClause = deserializeOptionBoxWithClause(pos + 120);
    node.exported = deserializeOptionModuleExportName(pos + 16);
    node.source = deserializeStringLiteral(pos + 72);
    node.attributes = withClause === null ? [] : withClause.attributes;
    parent = previousParent;
    return node;
  },
  deserializeExportSpecifier = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.local = deserializeModuleExportName(pos + 16);
    node.exported = deserializeModuleExportName(pos + 72);
    parent = previousParent;
    return node;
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
      previousParent = parent,
      node = (parent = {
        type: "V8IntrinsicExpression",
        name: null,
        arguments: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.name = deserializeIdentifierName(pos + 16);
    node.arguments = deserializeVecArgument(pos + 48);
    parent = previousParent;
    return node;
  },
  deserializeBooleanLiteral = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.raw = start === 0 && end === 0 ? null : value + "";
    parent = previousParent;
    return node;
  },
  deserializeNullLiteral = (pos) => {
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1];
    return {
      type: "Literal",
      value: null,
      raw: start === 0 && end === 0 ? null : "null",
      start,
      end,
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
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
      comment: takeComments(~int32[(pos >> 2) + 2]),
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
      comment: takeComments(~int32[(pos >> 2) + 2]),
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
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeRegExpLiteral = (pos) => {
    let start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      previousParent = parent,
      node = (parent = {
        type: "Literal",
        value: null,
        raw: int32[(pos >> 2) + 12] === 0 ? null : sourceText.slice(start, end),
        regex: null,
        start,
        end,
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      }),
      regex = deserializeRegExp(pos + 16),
      value = null;
    try {
      value = new RegExp(regex.pattern, regex.flags);
    } catch {}
    node.value = value;
    node.regex = regex;
    parent = previousParent;
    return node;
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
  },
  deserializeJSXElement = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      }),
      closingElement = deserializeOptionBoxJSXClosingElement(pos + 48),
      openingElement = deserializeJSXOpeningElement(int32[(pos >> 2) + 4]);
    closingElement === null && (openingElement.selfClosing = true);
    node.openingElement = openingElement;
    node.children = deserializeVecJSXChild(pos + 24);
    node.closingElement = closingElement;
    parent = previousParent;
    return node;
  },
  deserializeJSXOpeningElement = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.name = deserializeJSXElementName(pos + 16);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    node.attributes = deserializeVecJSXAttributeItem(pos + 40);
    parent = previousParent;
    return node;
  },
  deserializeJSXClosingElement = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "JSXClosingElement",
        name: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.name = deserializeJSXElementName(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeJSXFragment = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.openingFragment = deserializeJSXOpeningFragment(pos + 16);
    node.children = deserializeVecJSXChild(pos + 32);
    node.closingFragment = deserializeJSXClosingFragment(pos + 56);
    parent = previousParent;
    return node;
  },
  deserializeJSXOpeningFragment = (pos) => {
    let start, end;
    return {
      type: "JSXOpeningFragment",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeJSXClosingFragment = (pos) => {
    let start, end;
    return {
      type: "JSXClosingFragment",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeJSXElementName = (pos) => {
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
          comment: ident.comment,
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
          comment: thisExpr.comment,
          parent,
        };
      default:
        return null;
    }
  },
  deserializeJSXNamespacedName = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.namespace = deserializeJSXIdentifier(pos + 16);
    node.name = deserializeJSXIdentifier(pos + 48);
    parent = previousParent;
    return node;
  },
  deserializeJSXMemberExpression = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.object = deserializeJSXMemberExpressionObject(pos + 16);
    node.property = deserializeJSXIdentifier(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeJSXMemberExpressionObject = (pos) => {
    switch (uint8[pos]) {
      case 0:
        let ident = deserializeIdentifierReference(int32[(pos >> 2) + 2]);
        return {
          type: "JSXIdentifier",
          name: ident.name,
          start: ident.start,
          end: ident.end,
          range: ident.range,
          comment: ident.comment,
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
          comment: thisExpr.comment,
          parent,
        };
      default:
        return null;
    }
  },
  deserializeJSXExpressionContainer = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "JSXExpressionContainer",
        expression: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.expression = deserializeJSXExpression(pos + 16);
    parent = previousParent;
    return node;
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
    let start, end;
    return {
      type: "JSXEmptyExpression",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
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
      previousParent = parent,
      node = (parent = {
        type: "JSXAttribute",
        name: null,
        value: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.name = deserializeJSXAttributeName(pos + 16);
    node.value = deserializeOptionJSXAttributeValue(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeJSXSpreadAttribute = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "JSXSpreadAttribute",
        argument: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.argument = deserializeExpression(pos + 16);
    parent = previousParent;
    return node;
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
    let start,
      end,
      nameStrPos = int32[(pos >> 2) + 4],
      nameStrLen = int32[(pos >> 2) + 6];
    return {
      type: "JSXIdentifier",
      name:
        nameStrPos >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(nameStrPos - sourceStartPos, nameStrLen)
          : deserializeStrSlow(nameStrPos, nameStrLen),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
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
      previousParent = parent,
      node = (parent = {
        type: "JSXSpreadChild",
        expression: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return node;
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
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeTSThisParameter = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 24);
    parent = previousParent;
    return node;
  },
  deserializeTSEnumDeclaration = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.id = deserializeBindingIdentifier(pos + 16);
    node.body = deserializeTSEnumBody(pos + 48);
    parent = previousParent;
    return node;
  },
  deserializeTSEnumBody = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSEnumBody",
        members: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.members = deserializeVecTSEnumMember(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeTSEnumMember = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.id = deserializeTSEnumMemberName(pos + 16);
    node.initializer = deserializeOptionExpression(pos + 32);
    parent = previousParent;
    return node;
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
      previousParent = parent,
      node = (parent = {
        type: "TSTypeAnnotation",
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeTSLiteralType = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSLiteralType",
        literal: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.literal = deserializeTSLiteral(pos + 16);
    parent = previousParent;
    return node;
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.checkType = deserializeTSType(pos + 16);
    node.extendsType = deserializeTSType(pos + 32);
    node.trueType = deserializeTSType(pos + 48);
    node.falseType = deserializeTSType(pos + 64);
    parent = previousParent;
    return node;
  },
  deserializeTSUnionType = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSUnionType",
        types: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.types = deserializeVecTSType(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeTSIntersectionType = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSIntersectionType",
        types: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.types = deserializeVecTSType(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeTSParenthesizedType = (pos) => {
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
    let result = node;
    result.comment = takeComments(~int32[(pos >> 2) + 2]);
    return result;
  },
  deserializeTSTypeOperator = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return node;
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
      previousParent = parent,
      node = (parent = {
        type: "TSArrayType",
        elementType: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.elementType = deserializeTSType(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeTSIndexedAccessType = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.objectType = deserializeTSType(pos + 16);
    node.indexType = deserializeTSType(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeTSTupleType = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSTupleType",
        elementTypes: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.elementTypes = deserializeVecTSTupleElement(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeTSNamedTupleMember = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.label = deserializeIdentifierName(pos + 16);
    node.elementType = deserializeTSTupleElement(pos + 48);
    parent = previousParent;
    return node;
  },
  deserializeTSOptionalType = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSOptionalType",
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeTSRestType = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSRestType",
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return node;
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
    let start, end;
    return {
      type: "TSAnyKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeTSStringKeyword = (pos) => {
    let start, end;
    return {
      type: "TSStringKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeTSBooleanKeyword = (pos) => {
    let start, end;
    return {
      type: "TSBooleanKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeTSNumberKeyword = (pos) => {
    let start, end;
    return {
      type: "TSNumberKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeTSNeverKeyword = (pos) => {
    let start, end;
    return {
      type: "TSNeverKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeTSIntrinsicKeyword = (pos) => {
    let start, end;
    return {
      type: "TSIntrinsicKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeTSUnknownKeyword = (pos) => {
    let start, end;
    return {
      type: "TSUnknownKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeTSNullKeyword = (pos) => {
    let start, end;
    return {
      type: "TSNullKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeTSUndefinedKeyword = (pos) => {
    let start, end;
    return {
      type: "TSUndefinedKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeTSVoidKeyword = (pos) => {
    let start, end;
    return {
      type: "TSVoidKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeTSSymbolKeyword = (pos) => {
    let start, end;
    return {
      type: "TSSymbolKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeTSThisType = (pos) => {
    let start, end;
    return {
      type: "TSThisType",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeTSObjectKeyword = (pos) => {
    let start, end;
    return {
      type: "TSObjectKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeTSBigIntKeyword = (pos) => {
    let start, end;
    return {
      type: "TSBigIntKeyword",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
      parent,
    };
  },
  deserializeTSTypeReference = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.typeName = deserializeTSTypeName(pos + 16);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    parent = previousParent;
    return node;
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
      previousParent = parent,
      node = (parent = {
        type: "TSQualifiedName",
        left: null,
        right: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.left = deserializeTSTypeName(pos + 16);
    node.right = deserializeIdentifierName(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeTSTypeParameterInstantiation = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSTypeParameterInstantiation",
        params: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.params = deserializeVecTSType(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeTSTypeParameter = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.name = deserializeBindingIdentifier(pos + 16);
    node.constraint = deserializeOptionTSType(pos + 48);
    node.default = deserializeOptionTSType(pos + 64);
    parent = previousParent;
    return node;
  },
  deserializeTSTypeParameterDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSTypeParameterDeclaration",
        params: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.params = deserializeVecTSTypeParameter(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeTSTypeAliasDeclaration = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.id = deserializeBindingIdentifier(pos + 16);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 48);
    node.typeAnnotation = deserializeTSType(pos + 56);
    parent = previousParent;
    return node;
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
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
          comment: expression.comment,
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
          comment: object.comment,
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
  },
  deserializeTSInterfaceDeclaration = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.id = deserializeBindingIdentifier(pos + 16);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 48);
    node.extends = deserializeVecTSInterfaceHeritage(pos + 56);
    node.body = deserializeTSInterfaceBody(int32[(pos >> 2) + 20]);
    parent = previousParent;
    return node;
  },
  deserializeTSInterfaceBody = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSInterfaceBody",
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.body = deserializeVecTSSignature(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeTSPropertySignature = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.key = deserializePropertyKey(pos + 16);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    parent = previousParent;
    return node;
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.parameters = [deserializeTSIndexSignatureName(pos + 16)];
    node.typeAnnotation = deserializeTSTypeAnnotation(int32[(pos >> 2) + 14]);
    parent = previousParent;
    return node;
  },
  deserializeTSCallSignatureDeclaration = (pos) => {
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
        comment: mergeComments(
          takeComments(~int32[(pos >> 2) + 2]),
          takeComments(~int32[(int32[(pos >> 2) + 8] + 8) >> 2], true),
        ),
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
        comment: mergeComments(
          takeComments(~int32[(pos >> 2) + 2]),
          takeComments(~int32[(int32[(pos >> 2) + 12] + 8) >> 2], true),
        ),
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
  },
  deserializeTSConstructSignatureDeclaration = (pos) => {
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
        comment: mergeComments(
          takeComments(~int32[(pos >> 2) + 2]),
          takeComments(~int32[(int32[(pos >> 2) + 6] + 8) >> 2], true),
        ),
        parent,
      });
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    node.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
    node.returnType = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeTSIndexSignatureName = (pos) => {
    let start,
      end,
      nameStrPos = int32[(pos >> 2) + 4],
      nameStrLen = int32[(pos >> 2) + 6],
      previousParent = parent,
      node = (parent = {
        type: "Identifier",
        decorators: [],
        name:
          nameStrPos >= lastNonAsciiCharEndPos
            ? sourceTextLatin.substr(nameStrPos - sourceStartPos, nameStrLen)
            : deserializeStrSlow(nameStrPos, nameStrLen),
        optional: false,
        typeAnnotation: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.typeAnnotation = deserializeTSTypeAnnotation(int32[(pos >> 2) + 8]);
    parent = previousParent;
    return node;
  },
  deserializeTSInterfaceHeritage = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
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
          comment: expression.comment,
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
          comment: object.comment,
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
  },
  deserializeTSTypePredicate = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.parameterName = deserializeTSTypePredicateName(pos + 16);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation(pos + 32);
    parent = previousParent;
    return node;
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
      body = deserializeOptionBoxTSModuleBlock(pos + 72),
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
    node.comment = mergeComments(
      takeComments(~int32[(pos >> 2) + 2]),
      int32[(pos >> 2) + 16] === 0
        ? null
        : takeComments(~int32[(int32[(pos >> 2) + 16] + 8) >> 2], true),
    );
    return node;
  },
  deserializeTSNamespaceDeclaration = (pos) => {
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
                comment: body.comment,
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
              comment: body.comment,
              parent: innerId,
            };
      }
      body = body.body;
      node.body = body;
      body.parent = node;
    }
    parent = previousParent;
    node.comment = takeComments(~int32[(pos >> 2) + 2]);
    return node;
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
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
      comment: null,
      parent,
    };
    node.body = deserializeTSModuleBlock(pos + 24);
    parent = previousParent;
    return node;
  },
  deserializeTSModuleBlock = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSModuleBlock",
        body: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.body =
      int32[(pos >> 2) + 6] === 0
        ? deserializeVecStatement(pos + 40)
        : deserializeVecStatement(pos + 40, deserializeVecDirective(pos + 16));
    parent = previousParent;
    return node;
  },
  deserializeTSTypeLiteral = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSTypeLiteral",
        members: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.members = deserializeVecTSSignature(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeTSInferType = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSInferType",
        typeParameter: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.typeParameter = deserializeTSTypeParameter(int32[(pos >> 2) + 4]);
    parent = previousParent;
    return node;
  },
  deserializeTSTypeQuery = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.exprName = deserializeTSTypeQueryExprName(pos + 16);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 32);
    parent = previousParent;
    return node;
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.source = deserializeStringLiteral(pos + 16);
    node.options = deserializeOptionBoxObjectExpression(pos + 64);
    node.qualifier = deserializeOptionTSImportTypeQualifier(pos + 72);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation(pos + 88);
    parent = previousParent;
    return node;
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
      previousParent = parent,
      node = (parent = {
        type: "TSQualifiedName",
        left: null,
        right: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.left = deserializeTSImportTypeQualifier(pos + 16);
    node.right = deserializeIdentifierName(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeTSFunctionType = (pos) => {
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
        comment: mergeComments(
          takeComments(~int32[(pos >> 2) + 2]),
          takeComments(~int32[(int32[(pos >> 2) + 8] + 8) >> 2], true),
        ),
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
  },
  deserializeTSConstructorType = (pos) => {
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
        comment: mergeComments(
          takeComments(~int32[(pos >> 2) + 2]),
          takeComments(~int32[(int32[(pos >> 2) + 6] + 8) >> 2], true),
        ),
        parent,
      });
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration(pos + 16);
    node.params = deserializeFormalParameters(int32[(pos >> 2) + 6]);
    node.returnType = deserializeTSTypeAnnotation(int32[(pos >> 2) + 8]);
    parent = previousParent;
    return node;
  },
  deserializeTSMappedType = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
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
      previousParent = parent,
      node = (parent = {
        type: "TSTemplateLiteralType",
        quasis: null,
        types: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.quasis = deserializeVecTemplateElement(pos + 16);
    node.types = deserializeVecTSType(pos + 40);
    parent = previousParent;
    return node;
  },
  deserializeTSAsExpression = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.expression = deserializeExpression(pos + 16);
    node.typeAnnotation = deserializeTSType(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeTSSatisfiesExpression = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.expression = deserializeExpression(pos + 16);
    node.typeAnnotation = deserializeTSType(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeTSTypeAssertion = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.typeAnnotation = deserializeTSType(pos + 16);
    node.expression = deserializeExpression(pos + 32);
    parent = previousParent;
    return node;
  },
  deserializeTSImportEqualsDeclaration = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.id = deserializeBindingIdentifier(pos + 16);
    node.moduleReference = deserializeTSModuleReference(pos + 48);
    parent = previousParent;
    return node;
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
      previousParent = parent,
      node = (parent = {
        type: "TSExternalModuleReference",
        expression: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.expression = deserializeStringLiteral(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeTSNonNullExpression = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSNonNullExpression",
        expression: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeDecorator = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "Decorator",
        expression: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeTSExportAssignment = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSExportAssignment",
        expression: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.expression = deserializeExpression(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeTSNamespaceExportDeclaration = (pos) => {
    let start,
      end,
      previousParent = parent,
      node = (parent = {
        type: "TSNamespaceExportDeclaration",
        id: null,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.id = deserializeIdentifierName(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeTSInstantiationExpression = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.expression = deserializeExpression(pos + 16);
    node.typeArguments = deserializeTSTypeParameterInstantiation(int32[(pos >> 2) + 8]);
    parent = previousParent;
    return node;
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
      previousParent = parent,
      node = (parent = {
        type: "TSJSDocNullableType",
        typeAnnotation: null,
        postfix: uint8[pos + 12] === 1,
        start: (start = int32[pos >> 2]),
        end: (end = int32[(pos >> 2) + 1]),
        range: [start, end],
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeJSDocNonNullableType = (pos) => {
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
        comment: takeComments(~int32[(pos >> 2) + 2]),
        parent,
      });
    node.typeAnnotation = deserializeTSType(pos + 16);
    parent = previousParent;
    return node;
  },
  deserializeJSDocUnknownType = (pos) => {
    let start, end;
    return {
      type: "TSJSDocUnknownType",
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
      comment: takeComments(~int32[(pos >> 2) + 2]),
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
  deserializeNodeComment = (pos) => {
    let type = deserializeCommentKind(pos + 17),
      start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      // HTML comment discriminants equal their delimiter lengths (3 or 4).
      kind = uint8[pos + 17],
      newlines = uint8[pos + 19],
      content = uint8[pos + 20];
    return {
      type,
      value: sourceText.slice(start + (kind < 3 ? 2 : kind), end - (type === "Line" ? 0 : 2)),
      start,
      end,
      range: [start, end],
      precededByNewline: !!(newlines & 1),
      followedByNewline: !!(newlines & 2),
      isLegal: (content === 1 || content === 3) && uint8[pos + 18] === 0,
    };
  },
  deserializeComment = (pos) => {
    let type = deserializeCommentKind(pos + 17),
      start = int32[pos >> 2],
      end = int32[(pos >> 2) + 1],
      // HTML comment discriminants equal their delimiter lengths (3 or 4).
      kind = uint8[pos + 17];
    return {
      type,
      value: sourceText.slice(start + (kind < 3 ? 2 : kind), end - (type === "Line" ? 0 : 2)),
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
    let start,
      end,
      valueStrPos = int32[(pos >> 2) + 2],
      valueStrLen = int32[(pos >> 2) + 4];
    return {
      value:
        valueStrPos >= lastNonAsciiCharEndPos
          ? sourceTextLatin.substr(valueStrPos - sourceStartPos, valueStrLen)
          : deserializeStrSlow(valueStrPos, valueStrLen),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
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
        return null;
    }
  },
  deserializeExportEntry = (pos) => {
    let start, end;
    return {
      moduleRequest: deserializeOptionNameSpan(pos + 16),
      importName: deserializeExportImportName(pos + 40),
      exportName: deserializeExportExportName(pos + 72),
      localName: deserializeExportLocalName(pos + 104),
      isType: uint8[pos + 136] === 1,
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
    };
  },
  deserializeExportImportName = (pos) => {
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
        return null;
    }
  },
  deserializeExportExportName = (pos) => {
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
    let start, end;
    return {
      moduleRequest: deserializeSpan(pos + 8),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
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
    let start, end;
    return {
      message: deserializeOptionStr(pos + 8),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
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
    let start, end;
    return {
      moduleRequest: deserializeNameSpan(pos + 8),
      entries: deserializeVecImportEntry(pos + 32),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
    };
  },
  deserializeStaticExport = (pos) => {
    let start, end;
    return {
      entries: deserializeVecExportEntry(pos + 8),
      start: (start = int32[pos >> 2]),
      end: (end = int32[(pos >> 2) + 1]),
      range: [start, end],
    };
  };

function deserializeStrSlow(pos, len) {
  let end = pos + len,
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
    // Check if all bytes are ASCII, use `utf8Slice` if not.
    //
    // Check 16 bytes at a time. Read blocks of 4 `int32`s, starting with the aligned `int32`
    // which contains the first byte of the string. The blocks can include up to 3 bytes before
    // the string, and up to 15 bytes after it, so a non-ASCII byte just outside the string
    // produces a false positive. Non-ASCII characters are rare, and a false positive only causes
    // an unnecessary call to `utf8Slice`, not an incorrect result. So checking 16 bytes at a time
    // is a net win, despite occasional false positives.
    //
    // The reads stay within the source text, and memory just before and after it which has been
    // written to, so they can't touch uncommitted memory:
    //
    // - Start of source text is aligned on 64 (`SOURCE_ALIGNMENT`), or source text is a section
    //   of a larger source text whose start is (e.g. source text after a BOM, or a `<script>`
    //   section of a Vue file). So the bytes before the start of the source text, back to
    //   a multiple of 4, are part of the larger source text.
    //
    // - The source text (or the larger source text containing it) is followed by 64 bytes
    //   of zero padding (`SOURCE_PADDING`). So the 15 bytes after the end of the source text
    //   are part of the larger source text, or of the padding. Zero padding can't produce
    //   a false positive.
    //
    // Combine the `int32`s with `|`, and check for non-ASCII bytes once at the end.
    // That's cheaper than checking each block, and non-ASCII strings are rare,
    // so exiting the loop early would rarely gain anything.
    //
    // `len` is not 0 (checked above), so string covers at least 1 `int32`.
    let endPos32 = (end + 3) >> 2,
      pos32 = pos >> 2,
      bits = 0;
    do bits |= int32[pos32] | int32[pos32 + 1] | int32[pos32 + 2] | int32[pos32 + 3];
    while ((pos32 += 4) < endPos32);
    if (bits & 0x80808080) return utf8Slice.call(uint8, pos, end);
    // String is all ASCII, so slice from `sourceTextLatin`
    return sourceTextLatin.substr(pos - sourceStartPos, len);
  }
  // String is not in source region - use `fromCharCode.apply` with a temp array of correct length.
  // Copy bytes into temp array, and combine them with `|` to check for non-ASCII bytes once at the end.
  // If any byte is non-ASCII, use `utf8Slice`.
  //
  // This loop is byte-by-byte, because strings outside source text contain arbitrary AST data
  // or uninitialized bytes before/after them, so false positives are far more likely.
  //
  // `len` is not 0 (checked above), so string has at least 1 byte.
  let arr = stringDecodeArrays[len],
    i = 0,
    bits = 0;
  do bits |= arr[i] = uint8[pos + i];
  while (++i < len);
  if (bits >= 128) return utf8Slice.call(uint8, pos, end);
  // Call `fromCharCode` with temp array
  return fromCharCode.apply(null, arr);
}

const deserializeStr = (pos) => {
    let pos32 = pos >> 2,
      len = int32[pos32 + 2];
    pos = int32[pos32];
    // String which starts at or after end of last non-ASCII character in source text
    // is within source text, and all ASCII. So slice it from `sourceTextLatin`.
    if (pos >= lastNonAsciiCharEndPos) return sourceTextLatin.substr(pos - sourceStartPos, len);
    return deserializeStrSlow(pos, len);
  },
  deserializeVecComment = (pos) => {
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
  },
  deserializeOptionHashbang = (pos) =>
    int32[(pos >> 2) + 4] === 0 ? null : deserializeHashbang(pos),
  deserializeVecDirective = (pos) => {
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
  },
  deserializeVecStatement = (pos, arr) => {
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
  },
  deserializeVecArrayExpressionElement = (pos) => {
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
  },
  deserializeVecObjectPropertyKind = (pos) => {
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
  },
  deserializeVecTemplateElement = (pos) => {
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
  },
  deserializeVecExpression = (pos) => {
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
  },
  deserializeOptionBoxTSTypeParameterInstantiation = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeTSTypeParameterInstantiation(int32[pos >> 2]);

function deserializeJSStrSlow(pos, strPos, strLen) {
  if (uint8[pos + 12] === 0) return deserializeStrSlow(strPos, strLen);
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

const deserializeJSStr = (pos) => {
    let pos32 = pos >> 2,
      strPos = int32[pos32],
      len = int32[pos32 + 2];
    // String which starts at or after end of last non-ASCII character in source text
    // is within source text, and all ASCII. So slice it from `sourceTextLatin`.
    if (strPos >= lastNonAsciiCharEndPos)
      return sourceTextLatin.substr(strPos - sourceStartPos, len);
    return deserializeJSStrSlow(pos, strPos, len);
  },
  deserializeOptionJSStr = (pos) => (int32[pos >> 2] === 0 ? null : deserializeJSStr(pos)),
  deserializeVecArgument = (pos) => {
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
  },
  deserializeVecArrayAssignmentTargetElement = (pos) => {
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
  },
  deserializeOptionBoxAssignmentTargetRest = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeAssignmentTargetRest(int32[pos >> 2]),
  deserializeVecAssignmentTargetProperty = (pos) => {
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
  },
  deserializeOptionExpression = (pos) => (uint8[pos] === 255 ? null : deserializeExpression(pos)),
  deserializeVecVariableDeclarator = (pos) => {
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
  },
  deserializeOptionBoxTSTypeAnnotation = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeTSTypeAnnotation(int32[pos >> 2]),
  deserializeOptionStatement = (pos) => (uint8[pos] === 255 ? null : deserializeStatement(pos)),
  deserializeOptionForStatementInit = (pos) =>
    uint8[pos] === 255 ? null : deserializeForStatementInit(pos),
  deserializeOptionLabelIdentifier = (pos) =>
    int32[(pos >> 2) + 4] === 0 ? null : deserializeLabelIdentifier(pos),
  deserializeVecSwitchCase = (pos) => {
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
  },
  deserializeOptionBoxCatchClause = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeCatchClause(int32[pos >> 2]),
  deserializeOptionBoxBlockStatement = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeBlockStatement(int32[pos >> 2]),
  deserializeOptionCatchParameter = (pos) =>
    uint8[pos + 16] === 255 ? null : deserializeCatchParameter(pos),
  deserializeVecBindingProperty = (pos) => {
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
  },
  deserializeOptionBoxBindingRestElement = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeBindingRestElement(int32[pos >> 2]),
  deserializeVecArrayPatternElement = (pos) => {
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
  },
  deserializeVecDecorator = (pos) => {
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
  },
  deserializeOptionBoxExpression = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeExpression(int32[pos >> 2]),
  deserializeOptionTSAccessibility = (pos) =>
    uint8[pos] === 255 ? null : deserializeTSAccessibility(pos),
  deserializeVecTSClassImplements = (pos) => {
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
  },
  deserializeVecClassElement = (pos) => {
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
  },
  deserializeOptionImportPhase = (pos) => (uint8[pos] === 2 ? null : deserializeImportPhase(pos)),
  deserializeVecImportDeclarationSpecifier = (pos) => {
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
  },
  deserializeOptionVecImportDeclarationSpecifier = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeVecImportDeclarationSpecifier(pos),
  deserializeOptionBoxWithClause = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeWithClause(int32[pos >> 2]),
  deserializeVecImportAttribute = (pos) => {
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
  },
  deserializeVecExportSpecifier = (pos) => {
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
  },
  deserializeOptionModuleExportName = (pos) =>
    uint8[pos] === 255 ? null : deserializeModuleExportName(pos),
  deserializeOptionStr = (pos) => (int32[pos >> 2] === 0 ? null : deserializeStr(pos)),
  deserializeVecJSXChild = (pos) => {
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
  },
  deserializeOptionBoxJSXClosingElement = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeJSXClosingElement(int32[pos >> 2]),
  deserializeVecJSXAttributeItem = (pos) => {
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
  },
  deserializeOptionJSXAttributeValue = (pos) =>
    uint8[pos] === 255 ? null : deserializeJSXAttributeValue(pos),
  deserializeVecTSEnumMember = (pos) => {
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
  },
  deserializeVecTSType = (pos) => {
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
  },
  deserializeVecTSTupleElement = (pos) => {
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
  },
  deserializeOptionTSType = (pos) => (uint8[pos] === 255 ? null : deserializeTSType(pos)),
  deserializeVecTSTypeParameter = (pos) => {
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
  },
  deserializeVecTSInterfaceHeritage = (pos) => {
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
  },
  deserializeVecTSSignature = (pos) => {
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
  },
  deserializeVecErrorLabel = (pos) => {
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
  },
  deserializeOptionBoxErrorCode = (pos) =>
    int32[pos >> 2] === 0 ? null : deserializeErrorCode(int32[pos >> 2]),
  deserializeVecStaticImport = (pos) => {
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
  },
  deserializeVecStaticExport = (pos) => {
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
  },
  deserializeVecDynamicImport = (pos) => {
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
  },
  deserializeVecSpan = (pos) => {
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
  },
  deserializeVecImportEntry = (pos) => {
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
  },
  deserializeVecExportEntry = (pos) => {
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
  };
