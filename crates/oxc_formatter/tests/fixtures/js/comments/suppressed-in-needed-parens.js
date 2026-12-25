// The parens are not in the suppressed node, but the code needs them
try {} catch (
// prettier-ignore
a) {}
try {} catch (/* prettier-ignore */ {a,  b}) {}
try {} catch
// prettier-ignore
({a,  b}) {}

(// prettier-ignore
function () {}  ());
(/* prettier-ignore */ function () {}  ());
(/* prettier-ignore */ async  function () {}  ());
(/* prettier-ignore */ {}  .a);
x = () => (/* prettier-ignore */ {}  .a);

// Not needed
x = (/* prettier-ignore */ {}  .a);
(/* prettier-ignore */ [a]  .b);
