test /* comment1 */ ? /* comment2 */ consequent /* comment3 */ : /* comment4 */ alternative

test 
/* comment1 */ ? /* comment2 */ consequent 
/* comment3 */ : /* comment4 */ alternative

// In dropped parens, the suppression is for what is in them
x = a ? (/* c */ /* prettier-ignore */ b  *  c) + d : e;
x = a ? (/* prettier-ignore */ (/* c */ b)  *  c) + d : e;
