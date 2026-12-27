import { css } from 'styled-components';
var E = function (E) {
  E[E["A"] = 1] = "A";
  E[E["B"] = foo(css`color:red;`)] = "B";
  return E;
}(E || {});
