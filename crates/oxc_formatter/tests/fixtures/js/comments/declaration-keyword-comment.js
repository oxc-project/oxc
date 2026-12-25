// DIVERGENCES.md#operator-own-line-comment
// An own-line comment between the keyword and the first declarator keeps its line
var
/*istanbul ignore start*/
_base = _interopRequireDefault(require("./base"))
/*istanbul ignore end*/
;
const
/*c*/
x = 1;

// Behind the keyword on its line: a block one drops its break
var /*c*/
  y = require("./y");
var /*c*/ z = 1;
var // c
  w = 1;
var a = 1,
  /*c*/
  b = 2;
for (var /*c*/
  i = 0;;) {}
for (;;) var
/*c*/
v = 1;
const
// c
u = 1;
for (let
// c
t = 0;;) {}
