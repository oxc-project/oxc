var x;
x = function() {
  var _ref = babelHelpers.asyncToGenerator(function* () {});
  return function x() {
    return _ref.apply(this, arguments);
  };
}();
let f;
f = function() {
  var _ref2 = babelHelpers.asyncToGenerator(function* () {});
  return function f() {
    return _ref2.apply(this, arguments);
  };
}();
let xp;
xp = function() {
  var _ref3 = babelHelpers.asyncToGenerator(function* (a) {});
  return function xp(_x) {
    return _ref3.apply(this, arguments);
  };
}();
let fp;
fp = function() {
  var _ref4 = babelHelpers.asyncToGenerator(function* (a) {});
  return function fp(_x2) {
    return _ref4.apply(this, arguments);
  };
}();
const declArrow = function() {
  var _ref5 = babelHelpers.asyncToGenerator(function* () {});
  return function declArrow() {
    return _ref5.apply(this, arguments);
  };
}();
const declFunction = function() {
  var _ref6 = babelHelpers.asyncToGenerator(function* (a) {});
  return function declFunction(_x3) {
    return _ref6.apply(this, arguments);
  };
}();
const declZero = function() {
  var _ref7 = babelHelpers.asyncToGenerator(function* () {});
  return function declZero() {
    return _ref7.apply(this, arguments);
  };
}();
lp = function() {
  var _ref8 = babelHelpers.asyncToGenerator(function* () {});
  return function lp() {
    return _ref8.apply(this, arguments);
  };
}();
var lp;
const obj = {
  m: function() {
    var _ref9 = babelHelpers.asyncToGenerator(function* () {});
    return function m() {
      return _ref9.apply(this, arguments);
    };
  }(),
  mp: function() {
    var _ref10 = babelHelpers.asyncToGenerator(function* (a) {});
    return function mp(_x4) {
      return _ref10.apply(this, arguments);
    };
  }(),
  arrow: function() {
    var _ref11 = babelHelpers.asyncToGenerator(function* () {});
    return function arrow() {
      return _ref11.apply(this, arguments);
    };
  }(),
  __proto__: function() {
    var _ref12 = babelHelpers.asyncToGenerator(function* (a) {});
    return function(_x5) {
      return _ref12.apply(this, arguments);
    };
  }()
};
const computed = {
  ["__proto__"]: function() {
    var _ref13 = babelHelpers.asyncToGenerator(function* (a) {});
    return function __proto__(_x6) {
      return _ref13.apply(this, arguments);
    };
  }(),
  ["literal"]: function() {
    var _ref14 = babelHelpers.asyncToGenerator(function* (a) {});
    return function literal(_x7) {
      return _ref14.apply(this, arguments);
    };
  }()
};
let p;
p ??= function() {
  var _ref15 = babelHelpers.asyncToGenerator(function* () {});
  return function p() {
    return _ref15.apply(this, arguments);
  };
}();
let q;
q ||= function() {
  var _ref16 = babelHelpers.asyncToGenerator(function* () {});
  return function q() {
    return _ref16.apply(this, arguments);
  };
}();
let r = 1;
r &&= function() {
  var _ref17 = babelHelpers.asyncToGenerator(function* (a) {});
  return function r(_x8) {
    return _ref17.apply(this, arguments);
  };
}();
function withDefault(c = function() {
  var _ref18 = babelHelpers.asyncToGenerator(function* () {});
  return function c() {
    return _ref18.apply(this, arguments);
  };
}()) {
  return c;
}
function withDefaultArrow(c = function() {
  var _ref19 = babelHelpers.asyncToGenerator(function* () {});
  return function c() {
    return _ref19.apply(this, arguments);
  };
}()) {
  return c;
}
function withPatternDefault({ c = function() {
  var _ref20 = babelHelpers.asyncToGenerator(function* () {});
  return function c() {
    return _ref20.apply(this, arguments);
  };
}() } = {}) {
  return c;
}
const { k = function() {
  var _ref21 = babelHelpers.asyncToGenerator(function* () {});
  return function k() {
    return _ref21.apply(this, arguments);
  };
}() } = {};
const [l = function() {
  var _ref22 = babelHelpers.asyncToGenerator(function* () {});
  return function l() {
    return _ref22.apply(this, arguments);
  };
}()] = [];
let d;
({d = function() {
  var _ref23 = babelHelpers.asyncToGenerator(function* () {});
  return function d() {
    return _ref23.apply(this, arguments);
  };
}()} = {});
let e;
[e = function() {
  var _ref24 = babelHelpers.asyncToGenerator(function* () {});
  return function e() {
    return _ref24.apply(this, arguments);
  };
}()] = [];
let h;
({g: h = function() {
  var _ref25 = babelHelpers.asyncToGenerator(function* () {});
  return function h() {
    return _ref25.apply(this, arguments);
  };
}()} = {});
let j;
({i: j = function() {
  var _ref26 = babelHelpers.asyncToGenerator(function* () {});
  return function j() {
    return _ref26.apply(this, arguments);
  };
}()} = {});
const pf = (function() {
  var _ref27 = babelHelpers.asyncToGenerator(function* (a) {});
  return function pf(_x9) {
    return _ref27.apply(this, arguments);
  };
})();
const pa = function() {
  var _ref28 = babelHelpers.asyncToGenerator(function* (a) {});
  return function pa(_x10) {
    return _ref28.apply(this, arguments);
  };
}();
let px;
px = (function() {
  var _ref29 = babelHelpers.asyncToGenerator(function* (a) {});
  return function px(_x11) {
    return _ref29.apply(this, arguments);
  };
})();
let py;
py = function() {
  var _ref30 = babelHelpers.asyncToGenerator(function* (a) {});
  return function py(_x12) {
    return _ref30.apply(this, arguments);
  };
}();
let named;
named = function() {
  var _explicit = babelHelpers.asyncToGenerator(function* () {});
  function explicit() {
    return _explicit.apply(this, arguments);
  }
  return explicit;
}();
let shadowed;
shadowed = function() {
  var _ref31 = babelHelpers.asyncToGenerator(function* () {
    return shadowed;
  });
  return function shadowed() {
    return _ref31.apply(this, arguments);
  };
}();
