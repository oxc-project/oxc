// DIVERGENCES.md#declaration-keyword-comment-breaks
// The comments between the keyword and the first declarator keep their line breaks
var
/*istanbul ignore start*/
_base = _interopRequireDefault(require("./base"))
/*istanbul ignore end*/
;
const
/*c*/
x = 1;
var /*c*/
  y = require("./y");

// Unchanged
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
