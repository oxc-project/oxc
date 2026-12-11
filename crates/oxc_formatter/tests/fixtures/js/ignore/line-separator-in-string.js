// The strings contain a raw U+2028 LINE SEPARATOR and U+2029 PARAGRAPH SEPARATOR,
// which are valid in a string literal. A suppressed node prints them as is,
// like a formatted one, instead of turning them into a line break,
// which would end the string.

// prettier-ignore
const  a = [" ", " "];
const b = [" ", " "];
