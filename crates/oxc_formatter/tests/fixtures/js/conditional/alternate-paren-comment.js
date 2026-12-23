// An own-line comment in a nested conditional's dropped alternate parens
// is deferred to what follows, as without the parens
a ? (b ? c : (d
// c
)) : e;

(a ? b : (c
// c
)) ? d : e;
