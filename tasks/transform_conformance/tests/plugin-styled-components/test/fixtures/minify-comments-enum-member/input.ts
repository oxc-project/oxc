import { css } from 'styled-components';

enum E {
  A = 1,
  B = foo(css`/* ${A} */ color: red;`),
}
