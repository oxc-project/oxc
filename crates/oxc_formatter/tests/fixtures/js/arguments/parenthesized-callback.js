items.reduce(((sum, item) => { return sum + item; }), 0);
setTimeout((function () { run(); }), 500);
// A comment in dropped parens stays with its argument, before the comma
setTimeout((function () { run(); } /* inside */), 500);
foo((a /* c */), () => { x(); });
