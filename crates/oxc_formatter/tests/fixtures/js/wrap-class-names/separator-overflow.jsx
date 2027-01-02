// What follows the string on its line counts: a trailing `,` past the print width
// moves the last class down, so the string wraps (as a template).
const b = clsx("aaaaaaaaaa bbbbbbbbbb cccccccccc dddddddddd eeeeeeeeee ffffffffff gggggggggg");

// Same before another argument: the string never becomes a template that stays on one line.
const e = clsx("aaaaaaaaaa bbbbbbbbbb cccccccccc dddddddddd eeeeeeeeee ffffffffff gggggg", x);

// A preserved boundary space counts toward the last line, next to the delimiter.
const a = clsx(x + " aaaaaaaaaa bbbbbbbbbb cccccccccc dddddddddd eeeeeeeeee ffffffffff " + y);
