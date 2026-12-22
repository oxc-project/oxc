// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/raw_transfer.rs`.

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
// - Other properties never contain SMIs, so reading them skips the SMI check
//   (but V8 still checks e.g. that `int32` is an `Int32Array`).
const STATE = {
    uint8: null,
    int32: null,
    float64: null,
    sourceText: null,
    sourceTextLatin: null,
    sourceStartPos: 0,
    nonAsciiStrsEndPos: 0,
  },
  { fromCharCode } = String,
  { utf8Slice, latin1Slice } = Buffer.prototype,
  // Arrays used by `deserializeStrSlow` for passing to `String.fromCharCode`.
  // These arrays are reused over and over, avoiding allocating a new temporary array for each string.
  stringDecodeArrays = Array(31).fill(null);
for (let i = 0; i <= 30; i++) stringDecodeArrays[i] = Array(i).fill(0);

export const deserialize = (buffer, sourceText, sourceStartPos, sourceByteLen) =>
    deserializeWith(buffer, sourceText, sourceStartPos, sourceByteLen, deserializeRawTransferData),
  resetBuffer = () => {
    // Clear buffer and source text strings to allow them to be garbage collected
    STATE.uint8 = STATE.int32 = STATE.float64 = STATE.sourceText = STATE.sourceTextLatin = null;
  };

const deserializeWith = (buffer, sourceText, sourceStartPos, sourceByteLen, deserialize) => {
    var { int32 } = buffer;
    STATE.uint8 = buffer;
    STATE.int32 = int32;
    STATE.float64 = buffer.float64;
    STATE.sourceText = sourceText;
    STATE.sourceStartPos = sourceStartPos;
    STATE.sourceTextLatin =
      sourceText.length === sourceByteLen
        ? sourceText
        : latin1Slice.call(buffer, sourceStartPos, sourceStartPos + sourceByteLen);
    // Rust side copies strings in source text which contain non-ASCII characters
    // into a region of the arena which ends at `nonAsciiStrsEndPos`.
    // Strings which start before it are those copies, so contain non-ASCII characters.
    // If source text is all ASCII, no strings start before it.
    STATE.nonAsciiStrsEndPos = int32[536870894];
    var data = deserialize(int32[536870891]);
    resetBuffer();
    return data;
  },
  // Values of fieldless enums' variants. Each enum has a contiguous range in the array,
  // indexed by discriminant. Lookups in the array are inlined at call sites.
  ENUM_PAYLOADS = [
    "init",
    "get",
    "set",
    "var",
    "let",
    "const",
    "using",
    "await using",
    "FunctionDeclaration",
    "FunctionExpression",
    "TSDeclareFunction",
    "TSEmptyBodyFunctionExpression",
    "FormalParameter",
    "UniqueFormalParameters",
    "ArrowFormalParameters",
    "Signature",
    "ClassDeclaration",
    "ClassExpression",
    "MethodDefinition",
    "TSAbstractMethodDefinition",
    "PropertyDefinition",
    "TSAbstractPropertyDefinition",
    "constructor",
    "method",
    "get",
    "set",
    "AccessorProperty",
    "TSAbstractAccessorProperty",
    "source",
    "defer",
    null,
    "keyof",
    "unique",
    "readonly",
    "private",
    "protected",
    "public",
    null,
    "method",
    "get",
    "set",
    "module",
    "namespace",
    true,
    "+",
    "-",
    null,
    "value",
    "type",
    "Line",
    "Block",
    "Block",
    "Line",
    "Line",
    "script",
    "module",
    null,
    "commonjs",
    "=",
    "+=",
    "-=",
    "*=",
    "/=",
    "%=",
    "**=",
    "<<=",
    ">>=",
    ">>>=",
    "|=",
    "^=",
    "&=",
    "||=",
    "&&=",
    "??=",
    "==",
    "!=",
    "===",
    "!==",
    "<",
    "<=",
    ">",
    ">=",
    "+",
    "-",
    "*",
    "/",
    "%",
    "**",
    "<<",
    ">>",
    ">>>",
    "|",
    "^",
    "&",
    "in",
    "instanceof",
    "||",
    "&&",
    "??",
    "+",
    "-",
    "!",
    "~",
    "typeof",
    "void",
    "delete",
    "++",
    "--",
    "Error",
    "Warning",
    "Advice",
  ],
  // `RegExp` flags string for each possible value of `RegExpFlags`, indexed by its bits.
  // Deserializer for `RegExpFlags` gets the string from this table, rather than building it.
  // Created with `split`, as V8 internalizes strings of 1 or 2 characters which `split`
  // creates. That covers the flags of almost all `RegExp`s. The rest are sequential strings.
  REGEXP_FLAGS =
    ".g.i.gi.m.gm.im.gim.s.gs.is.gis.ms.gms.ims.gims.u.gu.iu.giu.mu.gmu.imu.gimu.su.gsu.isu.gisu.msu.gmsu.imsu.gimsu.y.gy.iy.giy.my.gmy.imy.gimy.sy.gsy.isy.gisy.msy.gmsy.imsy.gimsy.uy.guy.iuy.giuy.muy.gmuy.imuy.gimuy.suy.gsuy.isuy.gisuy.msuy.gmsuy.imsuy.gimsuy.d.dg.di.dgi.dm.dgm.dim.dgim.ds.dgs.dis.dgis.dms.dgms.dims.dgims.du.dgu.diu.dgiu.dmu.dgmu.dimu.dgimu.dsu.dgsu.disu.dgisu.dmsu.dgmsu.dimsu.dgimsu.dy.dgy.diy.dgiy.dmy.dgmy.dimy.dgimy.dsy.dgsy.disy.dgisy.dmsy.dgmsy.dimsy.dgimsy.duy.dguy.diuy.dgiuy.dmuy.dgmuy.dimuy.dgimuy.dsuy.dgsuy.disuy.dgisuy.dmsuy.dgmsuy.dimsuy.dgimsuy.v.gv.iv.giv.mv.gmv.imv.gimv.sv.gsv.isv.gisv.msv.gmsv.imsv.gimsv.uv.guv.iuv.giuv.muv.gmuv.imuv.gimuv.suv.gsuv.isuv.gisuv.msuv.gmsuv.imsuv.gimsuv.vy.gvy.ivy.givy.mvy.gmvy.imvy.gimvy.svy.gsvy.isvy.gisvy.msvy.gmsvy.imsvy.gimsvy.uvy.guvy.iuvy.giuvy.muvy.gmuvy.imuvy.gimuvy.suvy.gsuvy.isuvy.gisuvy.msuvy.gmsuvy.imsuvy.gimsuvy.dv.dgv.div.dgiv.dmv.dgmv.dimv.dgimv.dsv.dgsv.disv.dgisv.dmsv.dgmsv.dimsv.dgimsv.duv.dguv.diuv.dgiuv.dmuv.dgmuv.dimuv.dgimuv.dsuv.dgsuv.disuv.dgisuv.dmsuv.dgmsuv.dimsuv.dgimsuv.dvy.dgvy.divy.dgivy.dmvy.dgmvy.dimvy.dgimvy.dsvy.dgsvy.disvy.dgisvy.dmsvy.dgmsvy.dimsvy.dgimsvy.duvy.dguvy.diuvy.dgiuvy.dmuvy.dgmuvy.dimuvy.dgimuvy.dsuvy.dgsuvy.disuvy.dgisuvy.dmsuvy.dgmsuvy.dimsuvy.dgimsuvy".split(
      ".",
    ),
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
      };
    program.hashbang = deserializeOptionHashbang((pos + 56) | 0);
    var body = deserializeVecDirective((pos + 88) | 0);
    program.body = deserializeVecStatement((pos + 112) | 0, body);
    return program;
  },
  deserializeExpression = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeIdentifierName = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "Identifier",
        decorators: [],
        name: null,
        optional: false,
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.name =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    return node;
  },
  deserializeIdentifierReference = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "Identifier",
        decorators: [],
        name: null,
        optional: false,
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.name =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    return node;
  },
  deserializeBindingIdentifier = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "Identifier",
        decorators: [],
        name: null,
        optional: false,
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.name =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    return node;
  },
  deserializeLabelIdentifier = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "Identifier",
        decorators: [],
        name: null,
        optional: false,
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.name =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    return node;
  },
  deserializeThisExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "ThisExpression",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeArrayExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ArrayExpression",
        elements: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.elements = deserializeVecArrayExpressionElement((pos + 16) | 0);
    return node;
  },
  deserializeArrayExpressionElement = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeElision = (pos) => null,
  deserializeObjectExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ObjectExpression",
        properties: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.properties = deserializeVecObjectPropertyKind((pos + 16) | 0);
    return node;
  },
  deserializeObjectPropertyKind = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeObjectProperty(pos);
      case 1:
        return deserializeObjectMethodProperty(pos);
      case 2:
        return deserializeSpreadElement(pos);
      default:
        return null;
    }
  },
  deserializeObjectProperty = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "Property",
        kind: "init",
        key: null,
        value: null,
        method: false,
        shorthand: uint8[(pos + 12) | 0] !== 0,
        computed: uint8[(pos + 16) | 0] < 64,
        optional: false,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.key = deserializePropertyKey((pos + 16) | 0);
    node.value = deserializeExpression((pos + 32) | 0);
    return node;
  },
  deserializeObjectMethodProperty = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "Property",
        kind: ENUM_PAYLOADS[uint8[(pos + 12) | 0]],
        key: null,
        value: null,
        method: uint8[(pos + 12) | 0] === 0,
        shorthand: false,
        computed: uint8[(pos + 16) | 0] < 64,
        optional: false,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.key = deserializePropertyKey((pos + 16) | 0);
    node.value = deserializeFunction(int32[pos32 + 8]);
    return node;
  },
  deserializePropertyKey = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeTemplateLiteral = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TemplateLiteral",
        quasis: null,
        expressions: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.quasis = deserializeVecTemplateElement((pos + 16) | 0);
    node.expressions = deserializeVecExpression((pos + 40) | 0);
    return node;
  },
  deserializeTaggedTemplateExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TaggedTemplateExpression",
        tag: null,
        typeArguments: null,
        quasi: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.tag = deserializeExpression((pos + 16) | 0);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0);
    node.quasi = deserializeTemplateLiteral((pos + 40) | 0);
    return node;
  },
  deserializeTemplateElement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      value = deserializeTemplateElementValue((pos + 16) | 0),
      tail = STATE.uint8[(pos + 12) | 0];
    return {
      type: "TemplateElement",
      value,
      tail: tail !== 0,
      start: (int32[pos32] - 1) | 0,
      end: (int32[pos32 + 1] + 2 - tail) | 0,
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
  deserializeComputedMemberExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "MemberExpression",
        object: null,
        property: null,
        optional: STATE.uint8[(pos + 12) | 0] !== 0,
        computed: true,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.object = deserializeExpression((pos + 16) | 0);
    node.property = deserializeExpression((pos + 32) | 0);
    return node;
  },
  deserializeStaticMemberExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "MemberExpression",
        object: null,
        property: null,
        optional: STATE.uint8[(pos + 12) | 0] !== 0,
        computed: false,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.object = deserializeExpression((pos + 16) | 0);
    node.property = deserializeIdentifierName((pos + 32) | 0);
    return node;
  },
  deserializePrivateFieldExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "MemberExpression",
        object: null,
        property: null,
        optional: STATE.uint8[(pos + 12) | 0] !== 0,
        computed: false,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.object = deserializeExpression((pos + 16) | 0);
    node.property = deserializePrivateIdentifier((pos + 32) | 0);
    return node;
  },
  deserializeCallExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "CallExpression",
        callee: null,
        typeArguments: null,
        arguments: null,
        optional: STATE.uint8[(pos + 12) | 0] !== 0,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.callee = deserializeExpression((pos + 16) | 0);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0);
    node.arguments = deserializeVecArgument((pos + 40) | 0);
    return node;
  },
  deserializeNewExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "NewExpression",
        callee: null,
        typeArguments: null,
        arguments: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.callee = deserializeExpression((pos + 16) | 0);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0);
    node.arguments = deserializeVecArgument((pos + 40) | 0);
    return node;
  },
  deserializeImportMeta = (pos) => {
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
    };
    return node;
  },
  deserializeNewTarget = (pos) => {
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
    };
    return node;
  },
  deserializeSpreadElement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "SpreadElement",
        argument: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.argument = deserializeExpression((pos + 16) | 0);
    return node;
  },
  deserializeArgument = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeUpdateExpression = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "UpdateExpression",
        operator: ENUM_PAYLOADS[uint8[(pos + 12) | 0] + 106],
        prefix: uint8[(pos + 13) | 0] !== 0,
        argument: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.argument = deserializeSimpleAssignmentTarget((pos + 16) | 0);
    return node;
  },
  deserializeUnaryExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "UnaryExpression",
        operator: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 99],
        argument: null,
        prefix: true,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.argument = deserializeExpression((pos + 16) | 0);
    return node;
  },
  deserializeBinaryExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "BinaryExpression",
        left: null,
        operator: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 74],
        right: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.left = deserializeExpression((pos + 16) | 0);
    node.right = deserializeExpression((pos + 32) | 0);
    return node;
  },
  deserializePrivateInExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "BinaryExpression",
        left: null,
        operator: "in",
        right: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.left = deserializePrivateIdentifier((pos + 16) | 0);
    node.right = deserializeExpression((pos + 48) | 0);
    return node;
  },
  deserializeLogicalExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "LogicalExpression",
        left: null,
        operator: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 96],
        right: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.left = deserializeExpression((pos + 16) | 0);
    node.right = deserializeExpression((pos + 32) | 0);
    return node;
  },
  deserializeConditionalExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ConditionalExpression",
        test: null,
        consequent: null,
        alternate: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.test = deserializeExpression((pos + 16) | 0);
    node.consequent = deserializeExpression((pos + 32) | 0);
    node.alternate = deserializeExpression((pos + 48) | 0);
    return node;
  },
  deserializeAssignmentExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "AssignmentExpression",
        operator: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 58],
        left: null,
        right: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.left = deserializeAssignmentTarget((pos + 16) | 0);
    node.right = deserializeExpression((pos + 32) | 0);
    return node;
  },
  deserializeAssignmentTarget = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeSimpleAssignmentTarget = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeArrayAssignmentTarget = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ArrayPattern",
        decorators: [],
        elements: null,
        optional: false,
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      elements = deserializeVecArrayAssignmentTargetElement((pos + 16) | 0),
      rest = deserializeOptionBoxAssignmentTargetRest((pos + 40) | 0);
    rest !== null && elements.push(rest);
    node.elements = elements;
    return node;
  },
  deserializeObjectAssignmentTarget = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ObjectPattern",
        decorators: [],
        properties: null,
        optional: false,
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      properties = deserializeVecAssignmentTargetProperty((pos + 16) | 0),
      rest = deserializeOptionBoxAssignmentTargetRest((pos + 40) | 0);
    rest !== null && properties.push(rest);
    node.properties = properties;
    return node;
  },
  deserializeAssignmentTargetRest = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "RestElement",
        decorators: [],
        argument: null,
        optional: false,
        typeAnnotation: null,
        value: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.argument = deserializeAssignmentTarget((pos + 16) | 0);
    return node;
  },
  deserializeArrayAssignmentTargetElement = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeAssignmentTargetMaybeDefault = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeAssignmentTargetWithDefault = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "AssignmentPattern",
        decorators: [],
        left: null,
        right: null,
        optional: false,
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.left = deserializeAssignmentTarget((pos + 16) | 0);
    node.right = deserializeExpression((pos + 32) | 0);
    return node;
  },
  deserializeAssignmentTargetProperty = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeAssignmentTargetPropertyIdentifier(pos);
      case 1:
        return deserializeAssignmentTargetPropertyProperty(pos);
      default:
        return null;
    }
  },
  deserializeAssignmentTargetPropertyIdentifier = (pos) => {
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
      },
      key = deserializeIdentifierReference((pos + 16) | 0);
    node.key = key; // Clone `key`
    var value = {
        type: "Identifier",
        decorators: [],
        name: key.name,
        optional: false,
        typeAnnotation: null,
        start: key.start,
        end: key.end,
      },
      init = deserializeOptionExpression((pos + 48) | 0);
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
    node.value = value;
    return node;
  },
  deserializeAssignmentTargetPropertyProperty = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "Property",
        kind: "init",
        key: null,
        value: null,
        method: false,
        shorthand: false,
        computed: STATE.uint8[(pos + 16) | 0] < 64,
        optional: false,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.key = deserializePropertyKey((pos + 16) | 0);
    node.value = deserializeAssignmentTargetMaybeDefault((pos + 32) | 0);
    return node;
  },
  deserializeSequenceExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "SequenceExpression",
        expressions: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.expressions = deserializeVecExpression((pos + 16) | 0);
    return node;
  },
  deserializeSuper = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "Super",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeAwaitExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "AwaitExpression",
        argument: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.argument = deserializeExpression((pos + 16) | 0);
    return node;
  },
  deserializeChainExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ChainExpression",
        expression: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.expression = deserializeChainElement((pos + 16) | 0);
    return node;
  },
  deserializeChainElement = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeParenthesizedExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ParenthesizedExpression",
        expression: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.expression = deserializeExpression((pos + 16) | 0);
    return node;
  },
  deserializeStatement = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeDirective = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ExpressionStatement",
        expression: null,
        directive: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.expression = deserializeStringLiteral((pos + 16) | 0);
    var strOffset = (int32[pos32 + 16] - STATE.sourceStartPos) | 0;
    node.directive =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 18])
        : deserializeStrSlow((pos + 64) | 0);
    return node;
  },
  deserializeHashbang = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "Hashbang",
        value: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.value =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    return node;
  },
  deserializeBlockStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "BlockStatement",
        body: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.body = deserializeVecStatement((pos + 16) | 0);
    return node;
  },
  deserializeDeclaration = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeVariableDeclaration = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "VariableDeclaration",
        kind: ENUM_PAYLOADS[uint8[(pos + 12) | 0] + 3],
        declarations: null,
        declare: uint8[(pos + 13) | 0] !== 0,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.declarations = deserializeVecVariableDeclarator((pos + 16) | 0);
    return node;
  },
  deserializeVariableDeclarator = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "VariableDeclarator",
        id: null,
        init: null,
        definite: STATE.uint8[(pos + 12) | 0] !== 0,
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      pattern = deserializeBindingPattern((pos + 16) | 0),
      // This is an `Option<Box<TSTypeAnnotation>>`. 0 means `None`.
      typeAnnotationPtr = int32[pos32 + 8];
    typeAnnotationPtr !== 0
      && (pattern.end = (pattern.typeAnnotation =
        deserializeTSTypeAnnotation(typeAnnotationPtr)).end);
    node.id = pattern;
    node.init = deserializeOptionExpression((pos + 40) | 0);
    return node;
  },
  deserializeEmptyStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "EmptyStatement",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeExpressionStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ExpressionStatement",
        expression: null,
        directive: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.expression = deserializeExpression((pos + 16) | 0);
    return node;
  },
  deserializeIfStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "IfStatement",
        test: null,
        consequent: null,
        alternate: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.test = deserializeExpression((pos + 16) | 0);
    node.consequent = deserializeStatement((pos + 32) | 0);
    node.alternate = deserializeOptionStatement((pos + 48) | 0);
    return node;
  },
  deserializeDoWhileStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "DoWhileStatement",
        body: null,
        test: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.body = deserializeStatement((pos + 16) | 0);
    node.test = deserializeExpression((pos + 32) | 0);
    return node;
  },
  deserializeWhileStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "WhileStatement",
        test: null,
        body: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.test = deserializeExpression((pos + 16) | 0);
    node.body = deserializeStatement((pos + 32) | 0);
    return node;
  },
  deserializeForStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ForStatement",
        init: null,
        test: null,
        update: null,
        body: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.init = deserializeOptionForStatementInit((pos + 16) | 0);
    node.test = deserializeOptionExpression((pos + 32) | 0);
    node.update = deserializeOptionExpression((pos + 48) | 0);
    node.body = deserializeStatement((pos + 64) | 0);
    return node;
  },
  deserializeForStatementInit = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeForInStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ForInStatement",
        left: null,
        right: null,
        body: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.left = deserializeForStatementLeft((pos + 16) | 0);
    node.right = deserializeExpression((pos + 32) | 0);
    node.body = deserializeStatement((pos + 48) | 0);
    return node;
  },
  deserializeForStatementLeft = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeForOfStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ForOfStatement",
        await: STATE.uint8[(pos + 64) | 0] !== 0,
        left: null,
        right: null,
        body: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.left = deserializeForStatementLeft((pos + 16) | 0);
    node.right = deserializeExpression((pos + 32) | 0);
    node.body = deserializeStatement((pos + 48) | 0);
    return node;
  },
  deserializeContinueStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ContinueStatement",
        label: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.label = deserializeOptionLabelIdentifier((pos + 16) | 0);
    return node;
  },
  deserializeBreakStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "BreakStatement",
        label: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.label = deserializeOptionLabelIdentifier((pos + 16) | 0);
    return node;
  },
  deserializeReturnStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ReturnStatement",
        argument: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.argument = deserializeOptionExpression((pos + 16) | 0);
    return node;
  },
  deserializeWithStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "WithStatement",
        object: null,
        body: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.object = deserializeExpression((pos + 16) | 0);
    node.body = deserializeStatement((pos + 32) | 0);
    return node;
  },
  deserializeSwitchStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "SwitchStatement",
        discriminant: null,
        cases: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.discriminant = deserializeExpression((pos + 16) | 0);
    node.cases = deserializeVecSwitchCase((pos + 32) | 0);
    return node;
  },
  deserializeSwitchCase = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "SwitchCase",
        test: null,
        consequent: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.test = deserializeOptionExpression((pos + 16) | 0);
    node.consequent = deserializeVecStatement((pos + 32) | 0);
    return node;
  },
  deserializeLabeledStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "LabeledStatement",
        label: null,
        body: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.label = deserializeLabelIdentifier((pos + 16) | 0);
    node.body = deserializeStatement((pos + 48) | 0);
    return node;
  },
  deserializeThrowStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ThrowStatement",
        argument: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.argument = deserializeExpression((pos + 16) | 0);
    return node;
  },
  deserializeTryStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TryStatement",
        block: null,
        handler: null,
        finalizer: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.block = deserializeBlockStatement(int32[pos32 + 4]);
    node.handler = deserializeOptionBoxCatchClause((pos + 24) | 0);
    node.finalizer = deserializeOptionBoxBlockStatement((pos + 32) | 0);
    return node;
  },
  deserializeCatchClause = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "CatchClause",
        param: null,
        body: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.param = deserializeOptionCatchParameter((pos + 16) | 0);
    node.body = deserializeBlockStatement(int32[pos32 + 14]);
    return node;
  },
  deserializeCatchParameter = (pos) => {
    var pattern = deserializeBindingPattern((pos + 16) | 0),
      // This is an `Option<Box<TSTypeAnnotation>>`. 0 means `None`.
      typeAnnotationPtr = STATE.int32[(pos >> 2) + 8];
    typeAnnotationPtr !== 0
      && (pattern.end = (pattern.typeAnnotation =
        deserializeTSTypeAnnotation(typeAnnotationPtr)).end);
    return pattern;
  },
  deserializeDebuggerStatement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "DebuggerStatement",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeBindingPattern = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeBindingIdentifier(pos);
      case 1:
        return deserializeObjectPattern(pos);
      case 2:
        return deserializeArrayPattern(pos);
      case 3:
        return deserializeAssignmentPattern(pos);
      default:
        return null;
    }
  },
  deserializeAssignmentPattern = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "AssignmentPattern",
        decorators: [],
        left: null,
        right: null,
        optional: false,
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.left = deserializeBindingPattern((pos + 16) | 0);
    node.right = deserializeExpression((pos + 32) | 0);
    return node;
  },
  deserializeObjectPattern = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ObjectPattern",
        decorators: [],
        properties: null,
        optional: false,
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      properties = deserializeVecBindingProperty((pos + 16) | 0),
      rest = deserializeOptionBoxBindingRestElement((pos + 40) | 0);
    rest !== null && properties.push(rest);
    node.properties = properties;
    return node;
  },
  deserializeBindingProperty = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "Property",
        kind: "init",
        key: null,
        value: null,
        method: false,
        shorthand: uint8[(pos + 12) | 0] !== 0,
        computed: uint8[(pos + 16) | 0] < 64,
        optional: false,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.key = deserializePropertyKey((pos + 16) | 0);
    node.value = deserializeBindingPattern((pos + 32) | 0);
    return node;
  },
  deserializeArrayPattern = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ArrayPattern",
        decorators: [],
        elements: null,
        optional: false,
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      elements = deserializeVecArrayPatternElement((pos + 16) | 0),
      rest = deserializeOptionBoxBindingRestElement((pos + 40) | 0);
    rest !== null && elements.push(rest);
    node.elements = elements;
    return node;
  },
  deserializeArrayPatternElement = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeBindingRestElement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "RestElement",
        decorators: [],
        argument: null,
        optional: false,
        typeAnnotation: null,
        value: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.argument = deserializeBindingPattern((pos + 16) | 0);
    return node;
  },
  deserializeFunction = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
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
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.id = deserializeOptionBindingIdentifier((pos + 16) | 0);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 48) | 0);
    var params = deserializeFormalParameters(int32[pos32 + 16]),
      // This is an `Option<Box<TSThisParameter>>`. 0 means `None`.
      thisParamPtr = int32[pos32 + 14];
    thisParamPtr !== 0 && params.unshift(deserializeTSThisParameter(thisParamPtr));
    node.params = params;
    node.returnType = deserializeOptionBoxTSTypeAnnotation((pos + 72) | 0);
    node.body = deserializeOptionBoxFunctionBody((pos + 80) | 0);
    return node;
  },
  deserializeFormalParameters = (pos) => {
    var { int32 } = STATE,
      params = deserializeVecFormalParameter((pos + 16) | 0);
    pos = int32[(pos >> 2) + 10];
    if (pos !== 0) {
      var decorators,
        rest = {
          type: "RestElement",
          decorators: [],
          argument: null,
          optional: false,
          typeAnnotation: null,
          value: null,
          start: int32[(pos >> 2) + 10],
          end: int32[(pos >> 2) + 11],
        };
      rest.argument = deserializeBindingPattern((pos + 56) | 0);
      // `rest` already has `decorators: []`. Only replace it if there are any decorators.
      if (int32[(pos >> 2) + 6] !== 0) {
        decorators = rest.decorators = deserializeVecDecorator((pos + 16) | 0);
        rest.start = decorators[0].start;
      }
      // This is an `Option<Box<TSTypeAnnotation>>`. 0 means `None`.
      var typeAnnotationPtr = int32[(pos >> 2) + 18];
      typeAnnotationPtr !== 0
        && (rest.end = (rest.typeAnnotation = deserializeTSTypeAnnotation(typeAnnotationPtr)).end);
      params.push(rest);
    }
    return params;
  },
  deserializeFormalParameter = (pos) => {
    // Variables used only in TS or only in JS AST are declared here, not in the blocks
    // which use them, so the minifier can remove them when it removes those blocks
    var { int32, uint8 } = STATE,
      pos32 = pos >> 2,
      param,
      accessibility,
      readonly,
      override,
      optional,
      leftTypeAnnotation,
      typeAnnotation,
      pattern,
      initializer,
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
          start: int32[pos32],
          end: int32[pos32 + 1],
        };
        param.decorators = deserializeVecDecorator((pos + 16) | 0);
        pattern = param.left = deserializeBindingPattern((pos + 40) | 0);
        var typeAnnotationPtr = int32[pos32 + 14];
        if (typeAnnotationPtr !== 0) {
          leftTypeAnnotation = pattern.typeAnnotation =
            deserializeTSTypeAnnotation(typeAnnotationPtr);
          pattern.end = leftTypeAnnotation.end;
        }
        param.right = deserializeOptionBoxExpression((pos + 64) | 0);
      } else {
        param = deserializeBindingPattern((pos + 40) | 0);
        int32[pos32 + 6] !== 0 && (param.decorators = deserializeVecDecorator((pos + 16) | 0));
        param.optional = optional;
        var typeAnnotationPtr = int32[pos32 + 14];
        if (typeAnnotationPtr !== 0) {
          typeAnnotation = param.typeAnnotation = deserializeTSTypeAnnotation(typeAnnotationPtr);
          param.end = typeAnnotation.end;
        } else optional && (param.end = int32[pos32 + 1]);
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
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
      param.decorators = deserializeVecDecorator((pos + 16) | 0);
      if (hasInitializer) {
        pattern = deserializeBindingPattern((pos + 40) | 0);
        initializer = deserializeOptionBoxExpression((pos + 64) | 0);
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
        var typeAnnotationPtr = int32[pos32 + 14];
        if (typeAnnotationPtr !== 0) {
          patternTypeAnnotation = pattern.typeAnnotation =
            deserializeTSTypeAnnotation(typeAnnotationPtr);
          pattern.end = patternTypeAnnotation.end;
        }
        assignParam.right = initializer;
        param.parameter = assignParam;
      } else {
        pattern = param.parameter = deserializeBindingPattern((pos + 40) | 0);
        paramOptional = uint8[(pos + 12) | 0] !== 0;
        pattern.optional = paramOptional;
        var typeAnnotationPtr = int32[pos32 + 14];
        if (typeAnnotationPtr !== 0) {
          paramTypeAnnotation = pattern.typeAnnotation =
            deserializeTSTypeAnnotation(typeAnnotationPtr);
          pattern.end = paramTypeAnnotation.end;
        } else paramOptional && (pattern.end = int32[pos32 + 1]);
      }
    }
    return param;
  },
  deserializeFunctionBody = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "BlockStatement",
        body: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.body =
      int32[pos32 + 6] === 0
        ? deserializeVecStatement((pos + 40) | 0)
        : deserializeVecStatement((pos + 40) | 0, deserializeVecDirective((pos + 16) | 0));
    return node;
  },
  deserializeArrowFunctionBody = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeArrowFunctionExpression = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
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
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 16) | 0);
    node.params = deserializeFormalParameters(int32[pos32 + 6]);
    node.returnType = deserializeOptionBoxTSTypeAnnotation((pos + 32) | 0);
    node.body = deserializeArrowFunctionBody((pos + 40) | 0);
    return node;
  },
  deserializeYieldExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "YieldExpression",
        delegate: STATE.uint8[(pos + 12) | 0] !== 0,
        argument: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.argument = deserializeOptionExpression((pos + 16) | 0);
    return node;
  },
  deserializeClass = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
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
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      superClass = deserializeOptionExpression((pos + 80) | 0);
    node.decorators = deserializeVecDecorator((pos + 16) | 0);
    node.id = deserializeOptionBindingIdentifier((pos + 40) | 0);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 72) | 0);
    node.superClass = superClass;
    node.superTypeArguments =
      superClass === null ? null : deserializeOptionBoxTSTypeParameterInstantiation((pos + 96) | 0);
    node.implements = deserializeVecTSClassImplements((pos + 104) | 0);
    node.body = deserializeClassBody(int32[pos32 + 32]);
    return node;
  },
  deserializeClassBody = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ClassBody",
        body: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.body = deserializeVecClassElement((pos + 16) | 0);
    return node;
  },
  deserializeClassElement = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeMethodDefinition = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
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
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.decorators = deserializeVecDecorator((pos + 16) | 0);
    node.key = deserializePropertyKey((pos + 40) | 0);
    node.value = deserializeFunction(int32[pos32 + 14]);
    return node;
  },
  deserializePropertyDefinition = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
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
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.decorators = deserializeVecDecorator((pos + 16) | 0);
    node.key = deserializePropertyKey((pos + 40) | 0);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation((pos + 56) | 0);
    node.value = deserializeOptionExpression((pos + 64) | 0);
    return node;
  },
  deserializePrivateIdentifier = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "PrivateIdentifier",
        name: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.name =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    return node;
  },
  deserializeStaticBlock = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "StaticBlock",
        body: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.body = deserializeVecStatement((pos + 16) | 0);
    return node;
  },
  deserializeAccessorProperty = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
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
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.decorators = deserializeVecDecorator((pos + 16) | 0);
    node.key = deserializePropertyKey((pos + 40) | 0);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation((pos + 56) | 0);
    node.value = deserializeOptionExpression((pos + 64) | 0);
    return node;
  },
  deserializeImportExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ImportExpression",
        source: null,
        options: null,
        phase: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 28],
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.source = deserializeExpression((pos + 16) | 0);
    node.options = deserializeOptionExpression((pos + 32) | 0);
    return node;
  },
  deserializeImportDeclaration = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ImportDeclaration",
        specifiers: null,
        source: null,
        phase: ENUM_PAYLOADS[uint8[(pos + 12) | 0] + 28],
        attributes: null,
        importKind: ENUM_PAYLOADS[uint8[(pos + 13) | 0] + 47],
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    // This is an `Option<Vec<ImportDeclarationSpecifier>>`. 0 means `None`.
    node.specifiers =
      int32[pos32 + 4] === 0 ? [] : deserializeVecImportDeclarationSpecifier((pos + 16) | 0);
    node.source = deserializeStringLiteral((pos + 40) | 0);
    var withClausePos = int32[pos32 + 22];
    node.attributes =
      withClausePos === 0 ? [] : deserializeVecImportAttribute((withClausePos + 16) | 0);
    return node;
  },
  deserializeImportDeclarationSpecifier = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeImportSpecifier(pos);
      case 1:
        return deserializeImportDefaultSpecifier(pos);
      case 2:
        return deserializeImportNamespaceSpecifier(pos);
      default:
        return null;
    }
  },
  deserializeImportSpecifier = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ImportSpecifier",
        imported: null,
        local: null,
        importKind: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47],
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.imported = deserializeModuleExportName((pos + 16) | 0);
    node.local = deserializeBindingIdentifier((pos + 72) | 0);
    return node;
  },
  deserializeImportDefaultSpecifier = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ImportDefaultSpecifier",
        local: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.local = deserializeBindingIdentifier((pos + 16) | 0);
    return node;
  },
  deserializeImportNamespaceSpecifier = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ImportNamespaceSpecifier",
        local: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.local = deserializeBindingIdentifier((pos + 16) | 0);
    return node;
  },
  deserializeImportAttribute = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ImportAttribute",
        key: null,
        value: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.key = deserializeImportAttributeKey((pos + 16) | 0);
    node.value = deserializeStringLiteral((pos + 72) | 0);
    return node;
  },
  deserializeImportAttributeKey = (pos) => {
    switch (STATE.uint8[pos]) {
      case 0:
        return deserializeIdentifierName((pos + 8) | 0);
      case 1:
        return deserializeStringLiteral((pos + 8) | 0);
      default:
        return null;
    }
  },
  deserializeExportDeclaration = (pos) => {
    var { int32, uint8 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ExportNamedDeclaration",
        declaration: null,
        specifiers: [],
        source: null,
        exportKind: null,
        attributes: [],
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      declaration = deserializeDeclaration((pos + 16) | 0);
    node.declaration = declaration;
    node.exportKind =
      uint8[(pos + 16) | 0] === 35 || uint8[(pos + 16) | 0] === 36 || declaration.declare === true
        ? "type"
        : "value";
    return node;
  },
  deserializeExportNamedDeclaration = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ExportNamedDeclaration",
        declaration: null,
        specifiers: null,
        source: null,
        exportKind: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47],
        attributes: [],
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.specifiers = deserializeVecExportSpecifier((pos + 16) | 0);
    return node;
  },
  deserializeExportFromDeclaration = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ExportNamedDeclaration",
        declaration: null,
        specifiers: null,
        source: null,
        exportKind: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47],
        attributes: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.specifiers = deserializeVecExportSpecifier((pos + 16) | 0);
    node.source = deserializeStringLiteral((pos + 40) | 0);
    var withClausePos = int32[pos32 + 22];
    node.attributes =
      withClausePos === 0 ? [] : deserializeVecImportAttribute((withClausePos + 16) | 0);
    return node;
  },
  deserializeExportDefaultDeclaration = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ExportDefaultDeclaration",
        declaration: null,
        exportKind: "value",
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.declaration = deserializeExportDefaultDeclarationKind((pos + 16) | 0);
    return node;
  },
  deserializeExportAllDeclaration = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ExportAllDeclaration",
        exported: null,
        source: null,
        attributes: null,
        exportKind: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47],
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.exported = deserializeOptionModuleExportName((pos + 16) | 0);
    node.source = deserializeStringLiteral((pos + 72) | 0);
    var withClausePos = int32[pos32 + 30];
    node.attributes =
      withClausePos === 0 ? [] : deserializeVecImportAttribute((withClausePos + 16) | 0);
    return node;
  },
  deserializeExportSpecifier = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "ExportSpecifier",
        local: null,
        exported: null,
        exportKind: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47],
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.local = deserializeModuleExportName((pos + 16) | 0);
    node.exported = deserializeModuleExportName((pos + 72) | 0);
    return node;
  },
  deserializeExportDefaultDeclarationKind = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeModuleExportName = (pos) => {
    switch (STATE.uint8[pos]) {
      case 0:
        return deserializeIdentifierName((pos + 8) | 0);
      case 1:
        return deserializeIdentifierReference((pos + 8) | 0);
      case 2:
        return deserializeStringLiteral((pos + 8) | 0);
      default:
        return null;
    }
  },
  deserializeV8IntrinsicExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "V8IntrinsicExpression",
        name: null,
        arguments: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.name = deserializeIdentifierName((pos + 16) | 0);
    node.arguments = deserializeVecArgument((pos + 48) | 0);
    return node;
  },
  deserializeBooleanLiteral = (pos) => {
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
    };
  },
  deserializeNullLiteral = (pos) => {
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
    };
  },
  deserializeNumericLiteral = (pos) => {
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
      };
    node.raw = int32[pos32 + 4] === 0 ? null : STATE.sourceText.slice(start, end);
    return node;
  },
  deserializeStringLiteral = (pos) => {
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
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.value =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeJSStrSlow((pos + 16) | 0);
    node.raw = int32[pos32 + 8] === 0 ? null : STATE.sourceText.slice(start, end);
    return node;
  },
  deserializeBigIntLiteral = (pos) => {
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
      };
    node.raw = int32[pos32 + 8] === 0 ? null : STATE.sourceText.slice(start, end);
    return node;
  },
  deserializeRegExpLiteral = (pos) => {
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
  deserializeJSXElement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "JSXElement",
        openingElement: null,
        children: null,
        closingElement: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      closingElement = deserializeOptionBoxJSXClosingElement((pos + 48) | 0),
      openingElement = deserializeJSXOpeningElement(int32[pos32 + 4]);
    closingElement === null && (openingElement.selfClosing = true);
    node.openingElement = openingElement;
    node.children = deserializeVecJSXChild((pos + 24) | 0);
    node.closingElement = closingElement;
    return node;
  },
  deserializeJSXOpeningElement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "JSXOpeningElement",
        name: null,
        typeArguments: null,
        attributes: null,
        selfClosing: false,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.name = deserializeJSXElementName((pos + 16) | 0);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0);
    node.attributes = deserializeVecJSXAttributeItem((pos + 40) | 0);
    return node;
  },
  deserializeJSXClosingElement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "JSXClosingElement",
        name: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.name = deserializeJSXElementName((pos + 16) | 0);
    return node;
  },
  deserializeJSXFragment = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "JSXFragment",
        openingFragment: null,
        children: null,
        closingFragment: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.openingFragment = deserializeJSXOpeningFragment((pos + 16) | 0);
    node.children = deserializeVecJSXChild((pos + 32) | 0);
    node.closingFragment = deserializeJSXClosingFragment((pos + 56) | 0);
    return node;
  },
  deserializeJSXOpeningFragment = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "JSXOpeningFragment",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeJSXClosingFragment = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "JSXClosingFragment",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeJSXElementName = (enumPos) => {
    var { int32 } = STATE,
      pos = int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeJSXIdentifier(pos);
      case 1:
        var strOffset,
          ident = {
            type: "JSXIdentifier",
            name: null,
            start: int32[pos >> 2],
            end: int32[(pos >> 2) + 1],
          };
        ident.name =
          (strOffset = (int32[(pos >> 2) + 4] - STATE.sourceStartPos) | 0) >= 0
            ? STATE.sourceTextLatin.substr(strOffset, int32[(pos >> 2) + 6])
            : deserializeStrSlow((pos + 16) | 0);
        return ident;
      case 2:
        return deserializeJSXNamespacedName(pos);
      case 3:
        return deserializeJSXMemberExpression(pos);
      case 4:
        return {
          type: "JSXIdentifier",
          name: "this",
          start: int32[pos >> 2],
          end: int32[(pos >> 2) + 1],
        };
      default:
        return null;
    }
  },
  deserializeJSXNamespacedName = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "JSXNamespacedName",
        namespace: null,
        name: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.namespace = deserializeJSXIdentifier((pos + 16) | 0);
    node.name = deserializeJSXIdentifier((pos + 48) | 0);
    return node;
  },
  deserializeJSXMemberExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "JSXMemberExpression",
        object: null,
        property: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.object = deserializeJSXMemberExpressionObject((pos + 16) | 0);
    node.property = deserializeJSXIdentifier((pos + 32) | 0);
    return node;
  },
  deserializeJSXMemberExpressionObject = (enumPos) => {
    var { int32 } = STATE,
      pos = int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        var strOffset,
          ident = {
            type: "JSXIdentifier",
            name: null,
            start: int32[pos >> 2],
            end: int32[(pos >> 2) + 1],
          };
        ident.name =
          (strOffset = (int32[(pos >> 2) + 4] - STATE.sourceStartPos) | 0) >= 0
            ? STATE.sourceTextLatin.substr(strOffset, int32[(pos >> 2) + 6])
            : deserializeStrSlow((pos + 16) | 0);
        return ident;
      case 1:
        return deserializeJSXMemberExpression(pos);
      case 2:
        return {
          type: "JSXIdentifier",
          name: "this",
          start: int32[pos >> 2],
          end: int32[(pos >> 2) + 1],
        };
      default:
        return null;
    }
  },
  deserializeJSXExpressionContainer = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "JSXExpressionContainer",
        expression: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.expression = deserializeJSXExpression((pos + 16) | 0);
    return node;
  },
  deserializeJSXExpression = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeJSXEmptyExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "JSXEmptyExpression",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeJSXAttributeItem = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeJSXAttribute(pos);
      case 1:
        return deserializeJSXSpreadAttribute(pos);
      default:
        return null;
    }
  },
  deserializeJSXAttribute = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "JSXAttribute",
        name: null,
        value: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.name = deserializeJSXAttributeName((pos + 16) | 0);
    node.value = deserializeOptionJSXAttributeValue((pos + 32) | 0);
    return node;
  },
  deserializeJSXSpreadAttribute = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "JSXSpreadAttribute",
        argument: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.argument = deserializeExpression((pos + 16) | 0);
    return node;
  },
  deserializeJSXAttributeName = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeJSXIdentifier(pos);
      case 1:
        return deserializeJSXNamespacedName(pos);
      default:
        return null;
    }
  },
  deserializeJSXAttributeValue = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeStringLiteral(pos);
      case 1:
        return deserializeJSXExpressionContainer(pos);
      case 2:
        return deserializeJSXElement(pos);
      case 3:
        return deserializeJSXFragment(pos);
      default:
        return null;
    }
  },
  deserializeJSXIdentifier = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "JSXIdentifier",
        name: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.name =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    return node;
  },
  deserializeJSXChild = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeJSXSpreadChild = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "JSXSpreadChild",
        expression: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.expression = deserializeExpression((pos + 16) | 0);
    return node;
  },
  deserializeJSXText = (pos) => {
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
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.value =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    node.raw = int32[pos32 + 8] === 0 ? null : STATE.sourceText.slice(start, end);
    return node;
  },
  deserializeTSThisParameter = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "Identifier",
        decorators: [],
        name: "this",
        optional: false,
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation((pos + 24) | 0);
    return node;
  },
  deserializeTSEnumDeclaration = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSEnumDeclaration",
        id: null,
        body: null,
        const: uint8[(pos + 12) | 0] !== 0,
        declare: uint8[(pos + 13) | 0] !== 0,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.id = deserializeBindingIdentifier((pos + 16) | 0);
    node.body = deserializeTSEnumBody((pos + 48) | 0);
    return node;
  },
  deserializeTSEnumBody = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSEnumBody",
        members: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.members = deserializeVecTSEnumMember((pos + 16) | 0);
    return node;
  },
  deserializeTSEnumMember = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSEnumMember",
        id: null,
        initializer: null,
        computed: STATE.uint8[(pos + 16) | 0] >= 2,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.id = deserializeTSEnumMemberName((pos + 16) | 0);
    node.initializer = deserializeOptionExpression((pos + 32) | 0);
    return node;
  },
  deserializeTSEnumMemberName = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeIdentifierName(pos);
      case 1:
      case 2:
        return deserializeStringLiteral(pos);
      case 3:
        return deserializeTemplateLiteral(pos);
      default:
        return null;
    }
  },
  deserializeTSTypeAnnotation = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSTypeAnnotation",
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.typeAnnotation = deserializeTSType((pos + 16) | 0);
    return node;
  },
  deserializeTSLiteralType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSLiteralType",
        literal: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.literal = deserializeTSLiteral((pos + 16) | 0);
    return node;
  },
  deserializeTSLiteral = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeTSType = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeTSConditionalType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSConditionalType",
        checkType: null,
        extendsType: null,
        trueType: null,
        falseType: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.checkType = deserializeTSType((pos + 16) | 0);
    node.extendsType = deserializeTSType((pos + 32) | 0);
    node.trueType = deserializeTSType((pos + 48) | 0);
    node.falseType = deserializeTSType((pos + 64) | 0);
    return node;
  },
  deserializeTSUnionType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSUnionType",
        types: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.types = deserializeVecTSType((pos + 16) | 0);
    return node;
  },
  deserializeTSIntersectionType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSIntersectionType",
        types: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.types = deserializeVecTSType((pos + 16) | 0);
    return node;
  },
  deserializeTSParenthesizedType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSParenthesizedType",
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.typeAnnotation = deserializeTSType((pos + 16) | 0);
    return node;
  },
  deserializeTSTypeOperator = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSTypeOperator",
        operator: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 31],
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.typeAnnotation = deserializeTSType((pos + 16) | 0);
    return node;
  },
  deserializeTSArrayType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSArrayType",
        elementType: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.elementType = deserializeTSType((pos + 16) | 0);
    return node;
  },
  deserializeTSIndexedAccessType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSIndexedAccessType",
        objectType: null,
        indexType: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.objectType = deserializeTSType((pos + 16) | 0);
    node.indexType = deserializeTSType((pos + 32) | 0);
    return node;
  },
  deserializeTSTupleType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSTupleType",
        elementTypes: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.elementTypes = deserializeVecTSTupleElement((pos + 16) | 0);
    return node;
  },
  deserializeTSNamedTupleMember = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSNamedTupleMember",
        label: null,
        elementType: null,
        optional: STATE.uint8[(pos + 12) | 0] !== 0,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.label = deserializeIdentifierName((pos + 16) | 0);
    node.elementType = deserializeTSTupleElement((pos + 48) | 0);
    return node;
  },
  deserializeTSOptionalType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSOptionalType",
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.typeAnnotation = deserializeTSType((pos + 16) | 0);
    return node;
  },
  deserializeTSRestType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSRestType",
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.typeAnnotation = deserializeTSType((pos + 16) | 0);
    return node;
  },
  deserializeTSTupleElement = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeTSAnyKeyword = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "TSAnyKeyword",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeTSStringKeyword = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "TSStringKeyword",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeTSBooleanKeyword = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "TSBooleanKeyword",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeTSNumberKeyword = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "TSNumberKeyword",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeTSNeverKeyword = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "TSNeverKeyword",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeTSIntrinsicKeyword = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "TSIntrinsicKeyword",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeTSUnknownKeyword = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "TSUnknownKeyword",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeTSNullKeyword = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "TSNullKeyword",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeTSUndefinedKeyword = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "TSUndefinedKeyword",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeTSVoidKeyword = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "TSVoidKeyword",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeTSSymbolKeyword = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "TSSymbolKeyword",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeTSThisType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "TSThisType",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeTSObjectKeyword = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "TSObjectKeyword",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeTSBigIntKeyword = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "TSBigIntKeyword",
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeTSTypeReference = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSTypeReference",
        typeName: null,
        typeArguments: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.typeName = deserializeTSTypeName((pos + 16) | 0);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0);
    return node;
  },
  deserializeTSTypeName = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeIdentifierReference(pos);
      case 1:
        return deserializeTSQualifiedName(pos);
      case 2:
        return deserializeThisExpression(pos);
      default:
        return null;
    }
  },
  deserializeTSQualifiedName = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSQualifiedName",
        left: null,
        right: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.left = deserializeTSTypeName((pos + 16) | 0);
    node.right = deserializeIdentifierName((pos + 32) | 0);
    return node;
  },
  deserializeTSTypeParameterInstantiation = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSTypeParameterInstantiation",
        params: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.params = deserializeVecTSType((pos + 16) | 0);
    return node;
  },
  deserializeTSTypeParameter = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSTypeParameter",
        name: null,
        constraint: null,
        default: null,
        in: uint8[(pos + 12) | 0] !== 0,
        out: uint8[(pos + 13) | 0] !== 0,
        const: uint8[(pos + 14) | 0] !== 0,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.name = deserializeBindingIdentifier((pos + 16) | 0);
    node.constraint = deserializeOptionTSType((pos + 48) | 0);
    node.default = deserializeOptionTSType((pos + 64) | 0);
    return node;
  },
  deserializeTSTypeParameterDeclaration = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSTypeParameterDeclaration",
        params: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.params = deserializeVecTSTypeParameter((pos + 16) | 0);
    return node;
  },
  deserializeTSTypeAliasDeclaration = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSTypeAliasDeclaration",
        id: null,
        typeParameters: null,
        typeAnnotation: null,
        declare: STATE.uint8[(pos + 72) | 0] !== 0,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.id = deserializeBindingIdentifier((pos + 16) | 0);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 48) | 0);
    node.typeAnnotation = deserializeTSType((pos + 56) | 0);
    return node;
  },
  deserializeTSClassImplements = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSClassImplements",
        expression: null,
        typeArguments: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      expression = deserializeTSTypeName((pos + 16) | 0);
    if (STATE.uint8[(pos + 16) | 0] === 1) {
      var object = expression.left,
        { right } = expression,
        previous = (expression = {
          type: "MemberExpression",
          object,
          property: right,
          optional: false,
          computed: false,
          start: expression.start,
          end: expression.end,
        }),
        left;
      for (; object.type === "TSQualifiedName";) {
        left = object.left;
        right = object.right;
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
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0);
    return node;
  },
  deserializeTSInterfaceDeclaration = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSInterfaceDeclaration",
        id: null,
        typeParameters: null,
        extends: null,
        body: null,
        declare: STATE.uint8[(pos + 88) | 0] !== 0,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.id = deserializeBindingIdentifier((pos + 16) | 0);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 48) | 0);
    node.extends = deserializeVecTSInterfaceHeritage((pos + 56) | 0);
    node.body = deserializeTSInterfaceBody(int32[pos32 + 20]);
    return node;
  },
  deserializeTSInterfaceBody = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSInterfaceBody",
        body: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.body = deserializeVecTSSignature((pos + 16) | 0);
    return node;
  },
  deserializeTSPropertySignature = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSPropertySignature",
        computed: uint8[(pos + 16) | 0] < 64,
        optional: uint8[(pos + 12) | 0] !== 0,
        readonly: uint8[(pos + 13) | 0] !== 0,
        key: null,
        typeAnnotation: null,
        accessibility: null,
        static: false,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.key = deserializePropertyKey((pos + 16) | 0);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation((pos + 32) | 0);
    return node;
  },
  deserializeTSSignature = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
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
        return null;
    }
  },
  deserializeTSIndexSignature = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSIndexSignature",
        parameters: null,
        typeAnnotation: null,
        readonly: uint8[(pos + 12) | 0] !== 0,
        static: uint8[(pos + 13) | 0] !== 0,
        accessibility: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.parameters = [deserializeTSIndexSignatureName((pos + 16) | 0)];
    node.typeAnnotation = deserializeTSTypeAnnotation(int32[pos32 + 14]);
    return node;
  },
  deserializeTSCallSignatureDeclaration = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSCallSignatureDeclaration",
        typeParameters: null,
        params: null,
        returnType: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 16) | 0);
    var params = deserializeFormalParameters(int32[pos32 + 8]),
      // This is an `Option<Box<TSThisParameter>>`. 0 means `None`.
      thisParamPtr = int32[pos32 + 6];
    thisParamPtr !== 0 && params.unshift(deserializeTSThisParameter(thisParamPtr));
    node.params = params;
    node.returnType = deserializeOptionBoxTSTypeAnnotation((pos + 40) | 0);
    return node;
  },
  deserializeTSMethodSignature = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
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
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.key = deserializePropertyKey((pos + 16) | 0);
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 32) | 0);
    var params = deserializeFormalParameters(int32[pos32 + 12]),
      // This is an `Option<Box<TSThisParameter>>`. 0 means `None`.
      thisParamPtr = int32[pos32 + 10];
    thisParamPtr !== 0 && params.unshift(deserializeTSThisParameter(thisParamPtr));
    node.params = params;
    node.returnType = deserializeOptionBoxTSTypeAnnotation((pos + 56) | 0);
    return node;
  },
  deserializeTSConstructSignatureDeclaration = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSConstructSignatureDeclaration",
        typeParameters: null,
        params: null,
        returnType: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 16) | 0);
    node.params = deserializeFormalParameters(int32[pos32 + 6]);
    node.returnType = deserializeOptionBoxTSTypeAnnotation((pos + 32) | 0);
    return node;
  },
  deserializeTSIndexSignatureName = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "Identifier",
        decorators: [],
        name: null,
        optional: false,
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0;
    node.name =
      strOffset >= 0
        ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
        : deserializeStrSlow((pos + 16) | 0);
    node.typeAnnotation = deserializeTSTypeAnnotation(int32[pos32 + 8]);
    return node;
  },
  deserializeTSInterfaceHeritage = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSInterfaceHeritage",
        expression: null,
        typeArguments: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      },
      expression = deserializeTSTypeName((pos + 16) | 0);
    if (STATE.uint8[(pos + 16) | 0] === 1) {
      var object = expression.left,
        { right } = expression,
        previous = (expression = {
          type: "MemberExpression",
          object,
          property: right,
          optional: false,
          computed: false,
          start: expression.start,
          end: expression.end,
        }),
        left;
      for (; object.type === "TSQualifiedName";) {
        left = object.left;
        right = object.right;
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
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0);
    return node;
  },
  deserializeTSTypePredicate = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSTypePredicate",
        parameterName: null,
        asserts: STATE.uint8[(pos + 12) | 0] !== 0,
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.parameterName = deserializeTSTypePredicateName((pos + 16) | 0);
    node.typeAnnotation = deserializeOptionBoxTSTypeAnnotation((pos + 32) | 0);
    return node;
  },
  deserializeTSTypePredicateName = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeIdentifierName(pos);
      case 1:
        return deserializeTSThisType(pos);
      default:
        return null;
    }
  },
  deserializeTSExternalModuleDeclaration = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      start = int32[pos32],
      end = int32[pos32 + 1],
      declare = STATE.uint8[(pos + 80) | 0] !== 0,
      id = deserializeStringLiteral((pos + 16) | 0),
      withClausePos = int32[pos32 + 16],
      attributes =
        withClausePos === 0 ? null : deserializeVecImportAttribute((withClausePos + 16) | 0),
      body = deserializeOptionBoxTSModuleBlock((pos + 72) | 0);
    return attributes === null
      ? body === null
        ? {
            type: "TSModuleDeclaration",
            id,
            kind: "module",
            declare,
            global: false,
            start,
            end,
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
        };
  },
  deserializeTSNamespaceDeclaration = (pos) => {
    var { int32, uint8 } = STATE,
      pos32 = pos >> 2,
      start = int32[pos32],
      end = int32[pos32 + 1],
      declare = uint8[(pos + 65) | 0] !== 0,
      // `id` and `body` are deserialized before creating the node, so `parent` doesn't need to be set
      // to the node while deserializing them. Their `parent` is set afterwards instead.
      body = deserializeTSNamespaceDeclarationBody((pos + 48) | 0),
      id = deserializeBindingIdentifier((pos + 16) | 0),
      node;
    if (uint8[(pos + 48) | 0] === 1)
      node = {
        type: "TSModuleDeclaration",
        id,
        body,
        kind: ENUM_PAYLOADS[uint8[(pos + 64) | 0] + 41],
        declare,
        global: false,
        start,
        end,
      };
    else {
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
      };
      var innerId = body.id;
      if (innerId.type === "Identifier")
        node.id = {
          type: "TSQualifiedName",
          left: id,
          right: innerId,
          // Only store `start` and `end` if they're needed for `range`
          start: id.start,
          end: innerId.end,
        };
      else {
        // Replace `left` of innermost `TSQualifiedName` with a nested `TSQualifiedName` with
        // `id` of this namespace on left, and previous `left` on right.
        node.id = innerId;
        start = id.start;
        for (;;) {
          innerId.start = start;
          if (innerId.left.type === "Identifier") break;
          innerId = innerId.left;
        }
        var right = innerId.left;
        innerId.left = {
          type: "TSQualifiedName",
          left: id,
          right,
          start,
          // Only store `end` if it's needed for `range`
          end: right.end,
        };
      }
      body = body.body;
      node.body = body;
    }
    return node;
  },
  deserializeTSNamespaceDeclarationBody = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeTSNamespaceDeclaration(pos);
      case 1:
        return deserializeTSModuleBlock(pos);
      default:
        return null;
    }
  },
  deserializeTSGlobalDeclaration = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSModuleDeclaration",
        id: null,
        body: null,
        kind: "global",
        declare: STATE.uint8[(pos + 88) | 0] !== 0,
        global: true,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.id = {
      type: "Identifier",
      decorators: [],
      name: "global",
      optional: false,
      typeAnnotation: null,
      start: int32[pos32 + 4],
      end: int32[pos32 + 5],
    };
    node.body = deserializeTSModuleBlock((pos + 24) | 0);
    return node;
  },
  deserializeTSModuleBlock = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSModuleBlock",
        body: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.body =
      int32[pos32 + 6] === 0
        ? deserializeVecStatement((pos + 40) | 0)
        : deserializeVecStatement((pos + 40) | 0, deserializeVecDirective((pos + 16) | 0));
    return node;
  },
  deserializeTSTypeLiteral = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSTypeLiteral",
        members: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.members = deserializeVecTSSignature((pos + 16) | 0);
    return node;
  },
  deserializeTSInferType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSInferType",
        typeParameter: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.typeParameter = deserializeTSTypeParameter(int32[pos32 + 4]);
    return node;
  },
  deserializeTSTypeQuery = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSTypeQuery",
        exprName: null,
        typeArguments: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.exprName = deserializeTSTypeQueryExprName((pos + 16) | 0);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 32) | 0);
    return node;
  },
  deserializeTSTypeQueryExprName = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeIdentifierReference(pos);
      case 1:
        return deserializeTSQualifiedName(pos);
      case 2:
        return deserializeThisExpression(pos);
      case 3:
        return deserializeTSImportType(pos);
      default:
        return null;
    }
  },
  deserializeTSImportType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSImportType",
        source: null,
        options: null,
        qualifier: null,
        typeArguments: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.source = deserializeStringLiteral((pos + 16) | 0);
    node.options = deserializeOptionBoxObjectExpression((pos + 64) | 0);
    node.qualifier = deserializeOptionTSImportTypeQualifier((pos + 72) | 0);
    node.typeArguments = deserializeOptionBoxTSTypeParameterInstantiation((pos + 88) | 0);
    return node;
  },
  deserializeTSImportTypeQualifier = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeIdentifierName(pos);
      case 1:
        return deserializeTSImportTypeQualifiedName(pos);
      default:
        return null;
    }
  },
  deserializeTSImportTypeQualifiedName = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSQualifiedName",
        left: null,
        right: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.left = deserializeTSImportTypeQualifier((pos + 16) | 0);
    node.right = deserializeIdentifierName((pos + 32) | 0);
    return node;
  },
  deserializeTSFunctionType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSFunctionType",
        typeParameters: null,
        params: null,
        returnType: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 16) | 0);
    var params = deserializeFormalParameters(int32[pos32 + 8]),
      // This is an `Option<Box<TSThisParameter>>`. 0 means `None`.
      thisParamPtr = int32[pos32 + 6];
    thisParamPtr !== 0 && params.unshift(deserializeTSThisParameter(thisParamPtr));
    node.params = params;
    node.returnType = deserializeTSTypeAnnotation(int32[pos32 + 10]);
    return node;
  },
  deserializeTSConstructorType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSConstructorType",
        abstract: STATE.uint8[(pos + 40) | 0] !== 0,
        typeParameters: null,
        params: null,
        returnType: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.typeParameters = deserializeOptionBoxTSTypeParameterDeclaration((pos + 16) | 0);
    node.params = deserializeFormalParameters(int32[pos32 + 6]);
    node.returnType = deserializeTSTypeAnnotation(int32[pos32 + 8]);
    return node;
  },
  deserializeTSMappedType = (pos) => {
    var { uint8, int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSMappedType",
        key: null,
        constraint: null,
        nameType: null,
        typeAnnotation: null,
        optional: null,
        readonly: ENUM_PAYLOADS[(uint8[(pos + 97) | 0] & 3) + 43],
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.key = deserializeBindingIdentifier((pos + 16) | 0);
    node.constraint = deserializeTSType((pos + 48) | 0);
    node.nameType = deserializeOptionTSType((pos + 64) | 0);
    node.typeAnnotation = deserializeOptionTSType((pos + 80) | 0);
    var optional = ENUM_PAYLOADS[(uint8[(pos + 96) | 0] & 3) + 43];
    optional === null && (optional = false);
    node.optional = optional;
    return node;
  },
  deserializeTSTemplateLiteralType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSTemplateLiteralType",
        quasis: null,
        types: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.quasis = deserializeVecTemplateElement((pos + 16) | 0);
    node.types = deserializeVecTSType((pos + 40) | 0);
    return node;
  },
  deserializeTSAsExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSAsExpression",
        expression: null,
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.expression = deserializeExpression((pos + 16) | 0);
    node.typeAnnotation = deserializeTSType((pos + 32) | 0);
    return node;
  },
  deserializeTSSatisfiesExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSSatisfiesExpression",
        expression: null,
        typeAnnotation: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.expression = deserializeExpression((pos + 16) | 0);
    node.typeAnnotation = deserializeTSType((pos + 32) | 0);
    return node;
  },
  deserializeTSTypeAssertion = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSTypeAssertion",
        typeAnnotation: null,
        expression: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.typeAnnotation = deserializeTSType((pos + 16) | 0);
    node.expression = deserializeExpression((pos + 32) | 0);
    return node;
  },
  deserializeTSImportEqualsDeclaration = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSImportEqualsDeclaration",
        id: null,
        moduleReference: null,
        importKind: ENUM_PAYLOADS[STATE.uint8[(pos + 12) | 0] + 47],
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.id = deserializeBindingIdentifier((pos + 16) | 0);
    node.moduleReference = deserializeTSModuleReference((pos + 48) | 0);
    return node;
  },
  deserializeTSModuleReference = (enumPos) => {
    var pos = STATE.int32[(enumPos >> 2) + 2];
    switch (STATE.uint8[enumPos]) {
      case 0:
        return deserializeTSExternalModuleReference(pos);
      case 1:
        return deserializeIdentifierReference(pos);
      case 2:
        return deserializeTSQualifiedName(pos);
      default:
        return null;
    }
  },
  deserializeTSExternalModuleReference = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSExternalModuleReference",
        expression: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.expression = deserializeStringLiteral((pos + 16) | 0);
    return node;
  },
  deserializeTSNonNullExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSNonNullExpression",
        expression: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.expression = deserializeExpression((pos + 16) | 0);
    return node;
  },
  deserializeDecorator = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "Decorator",
        expression: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.expression = deserializeExpression((pos + 16) | 0);
    return node;
  },
  deserializeTSExportAssignment = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSExportAssignment",
        expression: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.expression = deserializeExpression((pos + 16) | 0);
    return node;
  },
  deserializeTSNamespaceExportDeclaration = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSNamespaceExportDeclaration",
        id: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.id = deserializeIdentifierName((pos + 16) | 0);
    return node;
  },
  deserializeTSInstantiationExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSInstantiationExpression",
        expression: null,
        typeArguments: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.expression = deserializeExpression((pos + 16) | 0);
    node.typeArguments = deserializeTSTypeParameterInstantiation(int32[pos32 + 8]);
    return node;
  },
  deserializeJSDocNullableType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSJSDocNullableType",
        typeAnnotation: null,
        postfix: STATE.uint8[(pos + 12) | 0] !== 0,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.typeAnnotation = deserializeTSType((pos + 16) | 0);
    return node;
  },
  deserializeJSDocNonNullableType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      node = {
        type: "TSJSDocNonNullableType",
        typeAnnotation: null,
        postfix: STATE.uint8[(pos + 12) | 0] !== 0,
        start: int32[pos32],
        end: int32[pos32 + 1],
      };
    node.typeAnnotation = deserializeTSType((pos + 16) | 0);
    return node;
  },
  deserializeJSDocUnknownType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    return {
      type: "TSJSDocUnknownType",
      start: int32[pos32],
      end: int32[pos32 + 1],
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
      node = {
        value: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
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
          value = {
            kind: "Name",
            name: null,
            start: int32[pos32 + 2],
            end: int32[pos32 + 3],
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
        };
      case 2:
        return {
          kind: "Default",
          name: null,
          start: int32[pos32 + 2],
          end: int32[pos32 + 3],
        };
      case 3:
        return {
          kind: "Source",
          name: null,
          start: int32[pos32 + 2],
          end: int32[pos32 + 3],
        };
      default:
        return null;
    }
  },
  deserializeExportEntry = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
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
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeExportImportName = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2;
    switch (STATE.uint8[pos]) {
      case 0:
        var strOffset,
          value = {
            kind: "Name",
            name: null,
            start: int32[pos32 + 2],
            end: int32[pos32 + 3],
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
        return {
          kind: "Source",
          name: null,
          start: int32[pos32 + 2],
          end: int32[pos32 + 3],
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
          value = {
            kind: "Name",
            name: null,
            start: int32[pos32 + 2],
            end: int32[pos32 + 3],
          };
        value.name =
          (strOffset = (int32[pos32 + 4] - STATE.sourceStartPos) | 0) >= 0
            ? STATE.sourceTextLatin.substr(strOffset, int32[pos32 + 6])
            : deserializeStrSlow((pos + 16) | 0);
        return value;
      case 1:
        return {
          kind: "Default",
          name: null,
          start: int32[pos32 + 2],
          end: int32[pos32 + 3],
        };
      case 2:
        return {
          kind: "None",
          name: null,
          start: null,
          end: null,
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
          value = {
            kind: "Name",
            name: null,
            start: int32[pos32 + 2],
            end: int32[pos32 + 3],
          };
        value.name =
          (strOffset = (int32[pos32 + 4] - sourceStartPos) | 0) >= 0
            ? sourceTextLatin.substr(strOffset, int32[pos32 + 6])
            : deserializeStrSlow((pos + 16) | 0);
        return value;
      case 1:
        var strOffset,
          value = {
            kind: "Default",
            name: null,
            start: int32[pos32 + 2],
            end: int32[pos32 + 3],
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
        };
      default:
        return null;
    }
  },
  deserializeDynamicImport = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      moduleRequest = deserializeSpan((pos + 8) | 0);
    return {
      moduleRequest,
      start: int32[pos32],
      end: int32[pos32 + 1],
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
      node = {
        message: null,
        start: int32[pos32],
        end: int32[pos32 + 1],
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
      moduleRequest = deserializeNameSpan((pos + 8) | 0),
      entries = deserializeVecImportEntry((pos + 32) | 0);
    return {
      moduleRequest,
      entries,
      start: int32[pos32],
      end: int32[pos32 + 1],
    };
  },
  deserializeStaticExport = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      entries = deserializeVecExportEntry((pos + 8) | 0);
    return {
      entries,
      start: int32[pos32],
      end: int32[pos32 + 1],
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
      // `len = arr.length` is a no-op - always `stringDecodeArrays[len].length === len`.
      // But bounding the loop with `arr.length` gives that to V8 as a static fact,
      // and allows it to remove the bounds checks on assignments to `arr[i]` in the loop.
      var arr = stringDecodeArrays[len],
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
  deserializeOptionHashbang = (pos) =>
    STATE.int32[(pos >> 2) + 4] === 0 ? null : deserializeHashbang(pos),
  deserializeVecDirective = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeDirective(pos);
      pos = (pos + 80) | 0;
    }
    return arr;
  },
  deserializeVecStatement = (pos, arr) => {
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
      arr[i] = deserializeStatement(pos);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeVecArrayExpressionElement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeArrayExpressionElement(pos);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeVecObjectPropertyKind = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeObjectPropertyKind(pos);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeVecTemplateElement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeTemplateElement(pos);
      pos = (pos + 48) | 0;
    }
    return arr;
  },
  deserializeVecExpression = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeExpression(pos);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeOptionBoxTSTypeParameterInstantiation = (pos) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeTSTypeParameterInstantiation(pos);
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
  deserializeVecArgument = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeArgument(pos);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeVecArrayAssignmentTargetElement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeArrayAssignmentTargetElement(pos);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeOptionBoxAssignmentTargetRest = (pos) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeAssignmentTargetRest(pos);
  },
  deserializeVecAssignmentTargetProperty = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeAssignmentTargetProperty(pos);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeOptionExpression = (pos) =>
    STATE.uint8[pos] === 255 ? null : deserializeExpression(pos),
  deserializeVecVariableDeclarator = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeVariableDeclarator(pos);
      pos = (pos + 56) | 0;
    }
    return arr;
  },
  deserializeOptionBoxTSTypeAnnotation = (pos) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeTSTypeAnnotation(pos);
  },
  deserializeOptionStatement = (pos) =>
    STATE.uint8[pos] === 255 ? null : deserializeStatement(pos),
  deserializeOptionForStatementInit = (pos) =>
    STATE.uint8[pos] === 255 ? null : deserializeForStatementInit(pos),
  deserializeOptionLabelIdentifier = (pos) =>
    STATE.int32[(pos >> 2) + 4] === 0 ? null : deserializeLabelIdentifier(pos),
  deserializeVecSwitchCase = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeSwitchCase(pos);
      pos = (pos + 56) | 0;
    }
    return arr;
  },
  deserializeOptionBoxCatchClause = (pos) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeCatchClause(pos);
  },
  deserializeOptionBoxBlockStatement = (pos) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeBlockStatement(pos);
  },
  deserializeOptionCatchParameter = (pos) =>
    STATE.uint8[(pos + 16) | 0] === 255 ? null : deserializeCatchParameter(pos),
  deserializeVecBindingProperty = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeBindingProperty(pos);
      pos = (pos + 48) | 0;
    }
    return arr;
  },
  deserializeOptionBoxBindingRestElement = (pos) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeBindingRestElement(pos);
  },
  deserializeVecArrayPatternElement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeArrayPatternElement(pos);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeOptionBindingIdentifier = (pos) =>
    STATE.int32[(pos >> 2) + 4] === 0 ? null : deserializeBindingIdentifier(pos),
  deserializeOptionBoxTSTypeParameterDeclaration = (pos) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeTSTypeParameterDeclaration(pos);
  },
  deserializeOptionBoxFunctionBody = (pos) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeFunctionBody(pos);
  },
  deserializeVecFormalParameter = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeFormalParameter(pos);
      pos = (pos + 72) | 0;
    }
    return arr;
  },
  deserializeVecDecorator = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeDecorator(pos);
      pos = (pos + 32) | 0;
    }
    return arr;
  },
  deserializeOptionBoxExpression = (pos) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeExpression(pos);
  },
  deserializeVecTSClassImplements = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeTSClassImplements(pos);
      pos = (pos + 40) | 0;
    }
    return arr;
  },
  deserializeVecClassElement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeClassElement(pos);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeVecImportDeclarationSpecifier = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeImportDeclarationSpecifier(pos);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeVecImportAttribute = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeImportAttribute(pos);
      pos = (pos + 120) | 0;
    }
    return arr;
  },
  deserializeVecExportSpecifier = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeExportSpecifier(pos);
      pos = (pos + 128) | 0;
    }
    return arr;
  },
  deserializeOptionModuleExportName = (pos) =>
    STATE.uint8[pos] === 255 ? null : deserializeModuleExportName(pos),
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
  deserializeVecJSXChild = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeJSXChild(pos);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeOptionBoxJSXClosingElement = (pos) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeJSXClosingElement(pos);
  },
  deserializeVecJSXAttributeItem = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeJSXAttributeItem(pos);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeOptionJSXAttributeValue = (pos) =>
    STATE.uint8[pos] === 255 ? null : deserializeJSXAttributeValue(pos),
  deserializeVecTSEnumMember = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeTSEnumMember(pos);
      pos = (pos + 48) | 0;
    }
    return arr;
  },
  deserializeVecTSType = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeTSType(pos);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeVecTSTupleElement = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeTSTupleElement(pos);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeOptionTSType = (pos) => (STATE.uint8[pos] === 255 ? null : deserializeTSType(pos)),
  deserializeVecTSTypeParameter = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeTSTypeParameter(pos);
      pos = (pos + 80) | 0;
    }
    return arr;
  },
  deserializeVecTSInterfaceHeritage = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeTSInterfaceHeritage(pos);
      pos = (pos + 40) | 0;
    }
    return arr;
  },
  deserializeVecTSSignature = (pos) => {
    var { int32 } = STATE,
      pos32 = pos >> 2,
      len = int32[pos32 + 2];
    if (len === 0) return [];
    pos = int32[pos32];
    var arr = Array(len);
    for (var i = 0; i < len; i = (i + 1) | 0) {
      arr[i] = deserializeTSSignature(pos);
      pos = (pos + 16) | 0;
    }
    return arr;
  },
  deserializeOptionBoxTSModuleBlock = (pos) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeTSModuleBlock(pos);
  },
  deserializeOptionBoxObjectExpression = (pos) => {
    pos = STATE.int32[pos >> 2];
    return pos === 0 ? null : deserializeObjectExpression(pos);
  },
  deserializeOptionTSImportTypeQualifier = (pos) =>
    STATE.uint8[pos] === 2 ? null : deserializeTSImportTypeQualifier(pos),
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
