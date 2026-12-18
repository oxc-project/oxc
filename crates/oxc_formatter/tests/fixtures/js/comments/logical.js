// A comment at the right edge prints behind the `;` on the first pass,
// past the formatter-added precedence parens it would ride outward on the second
// (Prettier's first pass keeps it inside, see DIVERGENCES.md#paren-comment-fixpoint)
code || !escapeless && (true /* 1 */ || false /* 2 */)
