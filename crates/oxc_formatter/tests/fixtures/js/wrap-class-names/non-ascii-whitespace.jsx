// Only ASCII whitespace separates classes: a non-breaking space at an edge is part of a class
const a = clsx(" aaaa bbbb");
const b = <div className=" foo bar" />;
const c = clsx(`foo bar `);
const d = clsx(" ");
