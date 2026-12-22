// Auto-generated code, DO NOT EDIT DIRECTLY!
// To edit this generated file you have to edit `tasks/ast_tools/src/generators/raw_transfer/mod.rs`.

// Tables shared by all raw transfer deserializers.

// Values of fieldless enums' variants. Each enum has a contiguous range in the array,
// indexed by discriminant. Lookups in the array are inlined at call sites.
export const ENUM_PAYLOADS = [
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
];

// `RegExp` flags string for each possible value of `RegExpFlags`, indexed by its bits.
// Deserializer for `RegExpFlags` gets the string from this table, rather than building it.
// Created with `split`, as V8 internalizes strings of 1 or 2 characters which `split`
// creates. That covers the flags of almost all `RegExp`s. The rest are sequential strings.
export const REGEXP_FLAGS =
  ".g.i.gi.m.gm.im.gim.s.gs.is.gis.ms.gms.ims.gims.u.gu.iu.giu.mu.gmu.imu.gimu.su.gsu.isu.gisu.msu.gmsu.imsu.gimsu.y.gy.iy.giy.my.gmy.imy.gimy.sy.gsy.isy.gisy.msy.gmsy.imsy.gimsy.uy.guy.iuy.giuy.muy.gmuy.imuy.gimuy.suy.gsuy.isuy.gisuy.msuy.gmsuy.imsuy.gimsuy.d.dg.di.dgi.dm.dgm.dim.dgim.ds.dgs.dis.dgis.dms.dgms.dims.dgims.du.dgu.diu.dgiu.dmu.dgmu.dimu.dgimu.dsu.dgsu.disu.dgisu.dmsu.dgmsu.dimsu.dgimsu.dy.dgy.diy.dgiy.dmy.dgmy.dimy.dgimy.dsy.dgsy.disy.dgisy.dmsy.dgmsy.dimsy.dgimsy.duy.dguy.diuy.dgiuy.dmuy.dgmuy.dimuy.dgimuy.dsuy.dgsuy.disuy.dgisuy.dmsuy.dgmsuy.dimsuy.dgimsuy.v.gv.iv.giv.mv.gmv.imv.gimv.sv.gsv.isv.gisv.msv.gmsv.imsv.gimsv.uv.guv.iuv.giuv.muv.gmuv.imuv.gimuv.suv.gsuv.isuv.gisuv.msuv.gmsuv.imsuv.gimsuv.vy.gvy.ivy.givy.mvy.gmvy.imvy.gimvy.svy.gsvy.isvy.gisvy.msvy.gmsvy.imsvy.gimsvy.uvy.guvy.iuvy.giuvy.muvy.gmuvy.imuvy.gimuvy.suvy.gsuvy.isuvy.gisuvy.msuvy.gmsuvy.imsuvy.gimsuvy.dv.dgv.div.dgiv.dmv.dgmv.dimv.dgimv.dsv.dgsv.disv.dgisv.dmsv.dgmsv.dimsv.dgimsv.duv.dguv.diuv.dgiuv.dmuv.dgmuv.dimuv.dgimuv.dsuv.dgsuv.disuv.dgisuv.dmsuv.dgmsuv.dimsuv.dgimsuv.dvy.dgvy.divy.dgivy.dmvy.dgmvy.dimvy.dgimvy.dsvy.dgsvy.disvy.dgisvy.dmsvy.dgmsvy.dimsvy.dgimsvy.duvy.dguvy.diuvy.dgiuvy.dmuvy.dgmuvy.dimuvy.dgimuvy.dsuvy.dgsuvy.disuvy.dgisuvy.dmsuvy.dgmsuvy.dimsuvy.dgimsuvy".split(
    ".",
  );

// Arrays used by `deserializeStrSlow` for passing to `String.fromCharCode`,
// indexed by length. These arrays are reused over and over, avoiding allocating
// a new temporary array for each string.
export const STRING_DECODE_ARRAYS = new Array(31).fill(null);
for (let i = 0; i <= 30; i++) {
  STRING_DECODE_ARRAYS[i] = new Array(i).fill(0);
}

// Empty typed arrays, which deserializers' `STATE` holds when not deserializing a file.
// `STATE.uint8`, `STATE.int32` and `STATE.float64` always contain a typed array of the same
// type, never `null`. So V8 tracks the type of those properties, and optimized code which
// reads them doesn't need to check their type.
const EMPTY_ARRAY_BUFFER = new ArrayBuffer(0);
export const EMPTY_UINT8_ARRAY = new Uint8Array(EMPTY_ARRAY_BUFFER);
export const EMPTY_INT32_ARRAY = new Int32Array(EMPTY_ARRAY_BUFFER);
export const EMPTY_FLOAT64_ARRAY = new Float64Array(EMPTY_ARRAY_BUFFER);
