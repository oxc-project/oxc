import { css } from 'styled-components';
import theme from './theme';
import { a, b, type C } from './values';
import type { D } from './types';

export const style = css`/* ${theme.color} ${a as D} */ color: ${b as C};`;
