## Summary

| language | files | match | semantics | invariant | uniform-rule | cost | style-hold | ❓ |
| :--- | ---: | ---: | :---: | :---: | :---: | :---: | :---: | :---: |
| javascript | 881/999 | 88.19% | 22 | 40 | 53 | 1 |  | 2 |
| jsx | 44/44 | 100.00% |  |  |  |  |  |  |
| typescript | 548/604 | 90.73% |  | 20 | 25 |  | 7 | 4 |
| tsx | 19/19 | 100.00% |  |  |  |  |  |  |
| json | 169/169 | 100.00% |  |  |  |  |  |  |
| json5 | 172/172 | 100.00% |  |  |  |  |  |  |
| jsonc | 158/158 | 100.00% |  |  |  |  |  |  |
| css | 133/157 | 84.71% | 1 |  | 22 | 1 |  |  |
| scss | 76/104 | 73.08% | 6 | 1 | 21 |  |  |  |
| less | 223/252 | 88.49% | 2 | 3 | 24 |  |  |  |
| graphql | 115/116 | 99.14% |  |  | 1 |  |  |  |
| yaml | 1007/1022 | 98.53% |  |  | 15 |  |  |  |
| markdown | 1341/1352 | 99.19% | 2 |  | 9 |  |  |  |
| html | 154/166 | 92.77% | 11 |  | 1 |  |  |  |
| angular-html | 64/87 | 73.56% | 11 | 1 | 10 | 1 |  |  |
| vue | 79/93 | 84.95% | 9 |  | 5 |  |  |  |

## javascript

### Differs from Prettier

- externals/prettier/js/last-argument-expansion/dangling-comment-in-arrow-function.js (💥, 0.00%)
  - ❓unclassified
- externals/prettier/js/test-declarations/jest-each.js (💥💥, 95.71%)
  - ❓unclassified
- externals/prettier/js/array-exprssion/numbers-with-holes.js (💥, 92.86%)
  - crates/oxc_formatter/DIVERGENCES.md#array-hole-comments
- externals/prettier/js/array-exprssion/numbers-with-tricky-comments.js (💥, 88.89%)
  - crates/oxc_formatter/DIVERGENCES.md#comma-comment-side
- externals/prettier/js/array-exprssion/preserve_empty_lines.js (💥, 98.65%)
  - crates/oxc_formatter/DIVERGENCES.md#kept-paren-comment-position
- externals/prettier/js/arrow-function/comments/multiple-comments-before-arrow.js (💥, 71.43%)
  - crates/oxc_formatter/DIVERGENCES.md#adjacent-comment-space
- externals/prettier/js/arrow-function/issue-17421.js (💥💥, 88.70%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/assignment-expression/comments/function.js (💥, 85.96%)
  - crates/oxc_formatter/DIVERGENCES.md#default-value-comment
- externals/prettier/js/assignment-expression/comments/string.js (💥, 96.59%)
  - crates/oxc_formatter/DIVERGENCES.md#eol-comment-after-assign-colon
- externals/prettier/js/await-expression/await-with-parens.js (💥, 85.71%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/binary-expression/inline-object-array.js (💥💥, 99.26%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/binary-expression/mutiple-comments/17192.js (💥✨, 95.83%)
  - crates/oxc_formatter/DIVERGENCES.md#operator-position-comment-double-space
- externals/prettier/js/call-expression/no-argument/no-arguments.js (💥, 61.54%)
  - crates/oxc_formatter/DIVERGENCES.md#callee-arguments-gap-comment
- externals/prettier/js/class-comment/misc.js (💥, 66.67%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/class-comment/superclass-2.js (💥, 75.00%)
  - crates/oxc_formatter/DIVERGENCES.md#kept-paren-comment-position
- externals/prettier/js/class-comment/superclass.js (💥, 70.33%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/class/assignment.js (💥, 76.47%)
  - crates/oxc_formatter/DIVERGENCES.md#assignment-class-heritage
- externals/prettier/js/comments-closure-typecast/issue-4124.js (💥, 83.33%)
  - crates/oxc_formatter/DIVERGENCES.md#mid-line-block-comment
- externals/prettier/js/comments-closure-typecast/issue-8045.js (💥, 71.43%)
  - crates/oxc_formatter/DIVERGENCES.md#mid-line-block-comment
- externals/prettier/js/comments-closure-typecast/issue-9358.js (💥, 73.33%)
  - crates/oxc_formatter/DIVERGENCES.md#mid-line-block-comment
- externals/prettier/js/comments/15661.js (💥💥, 90.79%)
  - crates/oxc_formatter/DIVERGENCES.md#kept-paren-comment-position
- externals/prettier/js/comments/array-and-object.js (💥💥, 62.50%)
  - crates/oxc_formatter/DIVERGENCES.md#eol-comment-after-assign-colon
- externals/prettier/js/comments/assignment-pattern.js (💥💥, 80.00%)
  - crates/oxc_formatter/DIVERGENCES.md#default-value-comment
- externals/prettier/js/comments/assignment/variable-declarator.js (💥, 70.83%)
  - crates/oxc_formatter/DIVERGENCES.md#eol-comment-after-assign-colon
- externals/prettier/js/comments/between-head-and-body/between-head-and-body.js (💥, 65.43%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
  - crates/oxc_formatter/DIVERGENCES.md#mid-line-block-comment
- externals/prettier/js/comments/between-head-and-body/empty-statement.js (💥, 72.73%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/comments/binary-expressions-block-comments.js (💥💥, 80.85%)
  - crates/oxc_formatter/DIVERGENCES.md#mid-line-block-comment
- externals/prettier/js/comments/dangling_for.js (💥💥, 20.00%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/comments/empty-statements.js (💥💥, 81.25%)
  - crates/oxc_formatter/DIVERGENCES.md#stray-semicolon-comment-blank-line
- externals/prettier/js/comments/function-declaration.js (💥💥, 92.80%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/comments/function/18146.js (💥, 51.80%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/comments/function/between-parentheses-and-function-body.js (💥, 47.62%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/comments/if.js (💥💥, 97.99%)
  - crates/oxc_formatter/DIVERGENCES.md#mid-line-block-comment
- externals/prettier/js/comments/in-list/dangling-comment-in-list.js (💥, 95.91%)
  - crates/oxc_formatter/DIVERGENCES.md#comment-free-layout-kept
- externals/prettier/js/comments/return-statement-2.js (💥💥, 94.96%)
  - crates/oxc_formatter/DIVERGENCES.md#kept-paren-comment-position
- externals/prettier/js/comments/return-statement.js (💥💥, 94.08%)
  - crates/oxc_formatter/DIVERGENCES.md#left-edge-paren-comment
- externals/prettier/js/comments/tagged-template-literal.js (💥💥, 85.71%)
  - crates/oxc_formatter/DIVERGENCES.md#member-line-comment-indent
- externals/prettier/js/comments/tagged-template-literal/11662.js (💥, 12.50%)
  - crates/oxc_formatter/DIVERGENCES.md#member-line-comment-indent
- externals/prettier/js/comments/try.js (💥💥, 66.67%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/comments/variable-declarator.js (💥💥, 82.35%)
  - crates/oxc_formatter/DIVERGENCES.md#eol-comment-after-assign-colon
- externals/prettier/js/comments/while-like/if.js (💥, 98.00%)
  - crates/oxc_formatter/DIVERGENCES.md#kept-paren-comment-position
- externals/prettier/js/comments/while-like/switch.js (💥, 82.22%)
  - crates/oxc_formatter/DIVERGENCES.md#kept-paren-comment-position
- externals/prettier/js/comments/while-like/while.js (💥, 97.62%)
  - crates/oxc_formatter/DIVERGENCES.md#kept-paren-comment-position
- externals/prettier/js/comments/while-like/with.js (💥, 96.00%)
  - crates/oxc_formatter/DIVERGENCES.md#with-object-binary-indent
- externals/prettier/js/conditional-expression/comments.js (💥, 93.60%)
  - crates/oxc_formatter/DIVERGENCES.md#conditional-operator-own-line-comment
- externals/prettier/js/decorators/export-comments.js (💥, 32.79%)
  - crates/oxc_formatter/DIVERGENCES.md#comment-free-layout-kept
- externals/prettier/js/destructuring-ignore/ignore.js (💥💥✨, 98.41%)
  - crates/oxc_formatter/DIVERGENCES.md#comma-comment-side
- externals/prettier/js/embeded/indention/19518.js (💥, 92.31%)
  - apps/oxfmt/DIVERGENCES.md#pre-like-template-expression
- externals/prettier/js/explicit-resource-management/valid-await-using-comments.js (💥, 88.24%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/export-default/class_instance.js (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#export-default-leftmost-parens
- externals/prettier/js/export-default/function_tostring.js (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#export-default-leftmost-parens
- externals/prettier/js/export-default/parentheses/snippet: #11 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#export-default-leftmost-parens
- externals/prettier/js/export-default/parentheses/snippet: #12 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#export-default-leftmost-parens
- externals/prettier/js/export-default/parentheses/snippet: #9 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#export-default-leftmost-parens
- externals/prettier/js/for-of-statement/comments.js (💥, 29.55%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/for-statement/9812-2.js (💥, 88.89%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/for-statement/continue-and-break-comment-without-blocks.js (💥, 81.16%)
  - crates/oxc_formatter/DIVERGENCES.md#deferred-own-line-comment-stays-own-line
- externals/prettier/js/function-first-param/function_expression.js (💥, 64.52%)
  - crates/oxc_formatter/DIVERGENCES.md#preserved-object-break-ignored
- externals/prettier/js/identifier/await/snippet: #0 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/await/snippet: #1 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/await/snippet: #10 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/await/snippet: #11 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/await/snippet: #12 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/await/snippet: #13 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/await/snippet: #14 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/await/snippet: #15 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/await/snippet: #16 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/await/snippet: #17 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/await/snippet: #2 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/await/snippet: #3 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/await/snippet: #4 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/await/snippet: #5 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/await/snippet: #6 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/await/snippet: #7 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/await/snippet: #8 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/await/snippet: #9 (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#await-yield-identifier-parens
- externals/prettier/js/identifier/parentheses/let.js (💥💥, 92.73%)
  - crates/oxc_formatter/DIVERGENCES.md#start-token-no-double-parens
- externals/prettier/js/if-statement/condition-break/boolean-expression.js (💥, 89.55%)
  - crates/oxc_formatter/DIVERGENCES.md#member-line-comment-indent
- externals/prettier/js/if-statement/expr_and_same_line_comments.js (💥, 81.93%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/if-statement/issue-15168.js (💥, 91.43%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/if-statement/non-block.js (💥, 82.35%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/ignore/issue-10661.js (💥, 75.47%)
  - crates/oxc_formatter/DIVERGENCES.md#member-property-own-line-comment
  - crates/oxc_formatter/DIVERGENCES.md#member-suppression-target
- externals/prettier/js/ignore/issue-11077.js (💥, 68.75%)
  - crates/oxc_formatter/DIVERGENCES.md#left-edge-paren-comment
- externals/prettier/js/ignore/issue-14404.js (💥, 33.33%)
  - crates/oxc_formatter/DIVERGENCES.md#left-edge-paren-comment
- externals/prettier/js/ignore/issue-9335.js (💥, 57.14%)
  - crates/oxc_formatter/DIVERGENCES.md#heritage-keyword-comment
- externals/prettier/js/ignore/semi/class-expression-decorator.js (💥💥, 70.00%)
  - crates/oxc_formatter/DIVERGENCES.md#left-edge-paren-comment
- externals/prettier/js/ignore/semi/head-ignored.js (💥✨, 50.00%)
  - crates/oxc_formatter/DIVERGENCES.md#left-edge-paren-comment
- externals/prettier/js/import-assertions/empty.js (💥, 71.43%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/import-assertions/keyword-detect.js (💥, 33.33%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/import-attributes/empty.js (💥, 71.43%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/import-attributes/keyword-detect.js (💥, 33.33%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/import-statement/empty-import/empty-import.js (💥, 85.37%)
  - crates/oxc_formatter/DIVERGENCES.md#operator-own-line-comment
- externals/prettier/js/label/comment.js (💥, 58.82%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/last-argument-expansion/edge_case.js (💥, 94.89%)
  - crates/oxc_formatter/DIVERGENCES.md#callee-arguments-gap-comment
- externals/prettier/js/logical-expression/multiple-comments/17192.js (💥💥, 80.95%)
  - crates/oxc_formatter/DIVERGENCES.md#eol-comment-after-assign-colon
- externals/prettier/js/method-chain/comment.js (💥, 91.80%)
  - crates/oxc_formatter/DIVERGENCES.md#return-member-comment-no-parens
- externals/prettier/js/method-chain/multiple-members.js (💥, 82.35%)
  - crates/oxc_formatter/DIVERGENCES.md#preserved-object-break-ignored
- externals/prettier/js/multiparser-comments/tagged.js (💥, 14.29%)
  - crates/oxc_formatter/DIVERGENCES.md#member-line-comment-indent
- externals/prettier/js/multiparser-css/styled-components.js (💥, 98.49%)
  - apps/oxfmt/DIVERGENCES.md#styled-extend-tag
- externals/prettier/js/nullish-coalescing/comments.js (💥, 84.00%)
  - crates/oxc_formatter/DIVERGENCES.md#kept-paren-comment-position
- externals/prettier/js/object-property-ignore/ignore.js (💥💥✨, 98.55%)
  - crates/oxc_formatter/DIVERGENCES.md#comma-comment-side
- externals/prettier/js/optional-chaining/comments.js (💥, 87.23%)
  - crates/oxc_formatter/DIVERGENCES.md#return-member-comment-no-parens
- externals/prettier/js/return-statement/comment.js (💥, 52.00%)
  - crates/oxc_formatter/DIVERGENCES.md#return-member-comment-no-parens
- externals/prettier/js/sequence-expression/parenthesized-trailing-comment.js (💥, 75.00%)
  - crates/oxc_formatter/DIVERGENCES.md#kept-paren-comment-position
- externals/prettier/js/sequence-expression/parenthesized.js (💥, 20.00%)
  - crates/oxc_formatter/DIVERGENCES.md#kept-paren-comment-position
- externals/prettier/js/switch/comments.js (💥, 96.97%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/template-literals/expressions.js (💥, 98.44%)
  - crates/oxc_formatter/DIVERGENCES.md#member-line-comment-indent
- externals/prettier/js/ternaries/indent-after-paren.js (💥💥💥💥, 99.14%)
  - crates/oxc_formatter/DIVERGENCES.md#computed-member-object-paren-break
- externals/prettier/js/throw-statement/comment.js (💥, 40.00%)
  - crates/oxc_formatter/DIVERGENCES.md#return-member-comment-no-parens
- externals/prettier/js/trailing-comma/trailing_whitespace.js (💥💥💥, 96.55%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/try-statement/try.js (💥, 44.44%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/js/unary-expression/comments.js (💥, 89.75%)
  - crates/oxc_formatter/DIVERGENCES.md#kept-paren-comment-position
- externals/prettier/js/yield-exprsssion/comment.js (💥, 94.12%)
  - crates/oxc_formatter/DIVERGENCES.md#mid-line-block-comment
- externals/prettier/jsx/comments/in-attributes.js (💥, 53.33%)
  - crates/oxc_formatter/DIVERGENCES.md#opener-own-line-comment
- externals/prettier/jsx/comments/in-end-tag.js (💥, 92.04%)
  - crates/oxc_formatter/DIVERGENCES.md#jsx-closing-tag-line-comment
- externals/prettier/jsx/comments/in-opening-tag-name.js (💥, 66.67%)
  - crates/oxc_formatter/DIVERGENCES.md#opener-own-line-comment
- externals/prettier/jsx/ignore/spread.js (💥, 90.48%)
  - crates/oxc_formatter/DIVERGENCES.md#jsx-spread-suppression
- externals/prettier/misc/embedded-language-formatting/in-javascript/test.js (💥✨, 96.00%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#unclosed-at-end

### Input variants differ

- externals/prettier/js/comments/dangling_for.js (BOM)
- externals/prettier/js/comments/trailing_space.js (BOM)
- externals/prettier/js/shebang/shebang-newline.js (BOM)
- externals/prettier/js/shebang/shebang.js (BOM)
- externals/prettier/js/shebang/snippet: Empty file with shebang (BOM)

## typescript

### Differs from Prettier

- externals/prettier/typescript/comments/first-argument/first-argument.ts (💥, 82.35%)
  - ❓unclassified
- externals/prettier/typescript/instantiation-expression/before-operator.ts (💥, 39.39%)
  - ❓unclassified
- externals/prettier/typescript/instantiation-expression/operand.ts (💥, 95.45%)
  - ❓unclassified
- externals/prettier/typescript/non-null/comments.ts (💥, 66.67%)
  - ❓unclassified
- externals/prettier/typescript/arrow-function/comments/issue-11100.ts (💥, 80.85%)
  - crates/oxc_formatter/DIVERGENCES.md#mid-line-block-comment
- externals/prettier/typescript/as/as-const/as-const.ts (💥, 66.67%)
  - crates/oxc_formatter/DIVERGENCES.md#binary-cast-own-line-comment
- externals/prettier/typescript/as/as.ts (💥, 97.74%)
  - crates/oxc_formatter/DIVERGENCES.md#union-annotation-flat-retry
- externals/prettier/typescript/as/break-after-keyword/18148.ts (💥, 93.33%)
  - crates/oxc_formatter/DIVERGENCES.md#union-annotation-flat-retry
- externals/prettier/typescript/as/comments/17407.ts (💥, 70.00%)
  - crates/oxc_formatter/DIVERGENCES.md#member-line-comment-indent
- externals/prettier/typescript/as/comments/18160.ts (💥, 64.71%)
  - crates/oxc_formatter/DIVERGENCES.md#binary-cast-own-line-comment
- externals/prettier/typescript/as/export_default_as.ts (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#export-default-leftmost-parens
- externals/prettier/typescript/call/callee-comments.ts (💥, 35.00%)
  - crates/oxc_formatter/DIVERGENCES.md#callee-arguments-gap-comment
- externals/prettier/typescript/class-comment/class-implements.ts (💥, 91.89%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
  - crates/oxc_formatter/DIVERGENCES.md#heritage-keyword-comment
- externals/prettier/typescript/class-comment/declare.ts (💥, 72.00%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/typescript/class-comment/generic.ts (💥, 88.46%)
  - crates/oxc_formatter/DIVERGENCES.md#callee-arguments-gap-comment
- externals/prettier/typescript/comments/11662.ts (💥, 12.50%)
  - crates/oxc_formatter/DIVERGENCES.md#member-line-comment-indent
- externals/prettier/typescript/comments/before-body/before-body.ts (💥, 57.89%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/typescript/comments/consistent-with-flow/19903.ts (💥, 50.00%)
  - crates/oxc_formatter/DIVERGENCES.md#type-own-line-comment
- externals/prettier/typescript/comments/method_types.ts (💥, 84.62%)
  - crates/oxc_formatter/DIVERGENCES.md#callee-arguments-gap-comment
  - crates/oxc_formatter/DIVERGENCES.md#member-separator-comment-side
- externals/prettier/typescript/comments/type-literals.ts (💥, 89.66%)
  - crates/oxc_formatter/DIVERGENCES.md#eol-comment-after-assign-colon
- externals/prettier/typescript/conditional-types/comments.ts (💥, 91.21%)
  - crates/oxc_formatter/DIVERGENCES.md#conditional-operator-own-line-comment
- externals/prettier/typescript/conformance/types/union/unionTypeCallSignatures.ts (💥, 85.25%)
  - crates/oxc_formatter/DIVERGENCES.md#union-annotation-flat-retry
- externals/prettier/typescript/conformance/types/union/unionTypeConstructSignatures.ts (💥, 91.62%)
  - crates/oxc_formatter/DIVERGENCES.md#union-annotation-flat-retry
- externals/prettier/typescript/conformance/types/union/unionTypeIndexSignature.ts (💥, 83.64%)
  - crates/oxc_formatter/DIVERGENCES.md#union-annotation-flat-retry
- externals/prettier/typescript/export-default/function_as.ts (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#export-default-leftmost-parens
- externals/prettier/typescript/import-export/empty-import.ts (💥, 85.37%)
  - crates/oxc_formatter/DIVERGENCES.md#operator-own-line-comment
- externals/prettier/typescript/import-type/long-module-name/long-module-name4.ts (💥, 91.53%)
  - crates/oxc_formatter/DIVERGENCES.md#type-own-line-comment
- externals/prettier/typescript/instantiation-expression/export-default-class.ts (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#export-default-leftmost-parens
- externals/prettier/typescript/instantiation-expression/export-default-function.ts (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#export-default-leftmost-parens
- externals/prettier/typescript/interface/comments-generic.ts (💥💥, 91.80%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/typescript/interface2/comments-declare.ts (💥, 60.00%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/typescript/interface2/comments.ts (💥, 65.79%)
  - crates/oxc_formatter/DIVERGENCES.md#head-body-comment-relocation
- externals/prettier/typescript/intersection/consistent-with-flow/intersection-parens.ts (💥, 97.67%)
  - crates/oxc_formatter/DIVERGENCES.md#type-alias-trailing-comment-move
- externals/prettier/typescript/intersection/consistent-with-flow/single-member.ts (💥, 85.44%)
  - crates/oxc_formatter/DIVERGENCES.md#eol-comment-after-assign-colon
- externals/prettier/typescript/intersection/intersection-parens.ts (💥💥✨, 99.29%)
  - crates/oxc_formatter/DIVERGENCES.md#type-alias-trailing-comment-move
- externals/prettier/typescript/keyword-types/keyword-types-with-parens-comments.ts (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#type-own-line-comment
- externals/prettier/typescript/prettier-ignore/issue-14238.ts (💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#left-edge-paren-comment
- externals/prettier/typescript/prettier-ignore/mapped-types.ts (💥, 89.39%)
  - crates/oxc_formatter/DIVERGENCES.md#union-suppression-whole
  - crates/oxc_formatter/DIVERGENCES.md#type-own-line-comment
- externals/prettier/typescript/property-signature/consistent-with-flow/comments.ts (💥, 85.11%)
  - crates/oxc_formatter/DIVERGENCES.md#annotation-comment-space
- externals/prettier/typescript/property-signature/consistent-with-flow/intersection.ts (💥, 42.86%)
  - crates/oxc_formatter/DIVERGENCES.md#type-own-line-comment
- externals/prettier/typescript/property-signature/consistent-with-flow/union.ts (💥, 80.00%)
  - crates/oxc_formatter/DIVERGENCES.md#eol-comment-after-assign-colon
- externals/prettier/typescript/satisfies-operators/export-default-as.ts (💥💥, 0.00%)
  - crates/oxc_formatter/DIVERGENCES.md#export-default-leftmost-parens
- externals/prettier/typescript/template-literals/member-expression.ts (💥, 79.17%)
  - crates/oxc_formatter/DIVERGENCES.md#member-line-comment-indent
- externals/prettier/typescript/type-parameters-arguments/18041.ts (💥, 91.43%)
  - crates/oxc_formatter/DIVERGENCES.md#comment-free-layout-kept
- externals/prettier/typescript/type-parameters-arguments/constraints-and-default.ts (💥, 91.67%)
  - crates/oxc_formatter/DIVERGENCES.md#union-annotation-flat-retry
- externals/prettier/typescript/union/5849.ts (💥, 95.38%)
  - crates/oxc_formatter/DIVERGENCES.md#eol-comment-after-assign-colon
- externals/prettier/typescript/union/comments/18106.ts (💥, 86.36%)
  - crates/oxc_formatter/DIVERGENCES.md#eol-comment-after-assign-colon
- externals/prettier/typescript/union/comments/18379.ts (💥, 92.31%)
  - crates/oxc_formatter/DIVERGENCES.md#union-suppression-whole
- externals/prettier/typescript/union/comments/18389.ts (💥, 85.00%)
  - crates/oxc_formatter/DIVERGENCES.md#mid-line-block-comment
- externals/prettier/typescript/union/comments/18787.ts (💥, 94.34%)
  - crates/oxc_formatter/DIVERGENCES.md#operator-own-line-comment
- externals/prettier/typescript/union/consistent-with-flow/81-characters.ts (💥, 53.85%)
  - crates/oxc_formatter/DIVERGENCES.md#union-annotation-flat-retry
- externals/prettier/typescript/union/consistent-with-flow/comment.ts (💥, 87.50%)
  - crates/oxc_formatter/DIVERGENCES.md#eol-comment-after-assign-colon
- externals/prettier/typescript/union/consistent-with-flow/leading-comments.ts (💥, 90.14%)
  - crates/oxc_formatter/DIVERGENCES.md#eol-comment-after-assign-colon
  - crates/oxc_formatter/DIVERGENCES.md#union-leading-pipe-comment-normalization
- externals/prettier/typescript/union/consistent-with-flow/prettier-ignore.ts (💥, 88.00%)
  - crates/oxc_formatter/DIVERGENCES.md#union-suppression-whole
- externals/prettier/typescript/union/consistent-with-flow/single-type.ts (💥, 97.50%)
  - crates/oxc_formatter/DIVERGENCES.md#union-leading-pipe-comment-normalization
- externals/prettier/typescript/union/union-parens.ts (💥, 97.67%)
  - crates/oxc_formatter/DIVERGENCES.md#type-alias-trailing-comment-move
  - crates/oxc_formatter/DIVERGENCES.md#union-annotation-flat-retry

## css

### Differs from Prettier

- externals/prettier/css/atrule/supports.css (💥, 95.22%)
  - crates/oxc_formatter_css/DIVERGENCES.md#supports-declaration-as-in-rule
- externals/prettier/css/comments/at-rules.css (💥, 60.77%)
  - crates/oxc_formatter_css/DIVERGENCES.md#commented-as-uncommented
  - crates/oxc_formatter_css/DIVERGENCES.md#own-line-comment-before-block
  - crates/oxc_formatter_css/DIVERGENCES.md#import-media-feature-flat
  - crates/oxc_formatter_css/DIVERGENCES.md#supports-declaration-as-in-rule
  - crates/oxc_formatter_css/DIVERGENCES.md#block-comment-ending-line
- externals/prettier/css/comments/declaration.css (💥, 88.27%)
  - crates/oxc_formatter_css/DIVERGENCES.md#terminator-gap-normalized
  - crates/oxc_formatter_css/DIVERGENCES.md#declaration-colon-comments
  - crates/oxc_formatter_css/DIVERGENCES.md#block-comment-ending-line
- externals/prettier/css/fill-value/fill.css (💥, 93.33%)
  - crates/oxc_formatter_css/DIVERGENCES.md#signed-value-resplit
- externals/prettier/css/font/font.css (💥, 79.41%)
  - crates/oxc_formatter_css/DIVERGENCES.md#slash-spacing
  - crates/oxc_formatter_css/DIVERGENCES.md#math-function-operator-spacing
- externals/prettier/css/parens/empty-lines.css (💥, 31.58%)
  - crates/oxc_formatter_css/DIVERGENCES.md#substituted-raw-verbatim
- externals/prettier/css/parens/parens.css (💥, 91.72%)
  - crates/oxc_formatter_css/DIVERGENCES.md#unary-plus-glue
  - crates/oxc_formatter_css/DIVERGENCES.md#css-glued-minus-paren
  - crates/oxc_formatter_css/DIVERGENCES.md#slash-spacing
- externals/prettier/css/postcss-8-improment/test.css (💥, 88.24%)
  - crates/oxc_formatter_css/DIVERGENCES.md#custom-property-raw-verbatim
- externals/prettier/css/postcss-plugins/postcss-nesting.css (💥, 97.66%)
  - crates/oxc_formatter_css/DIVERGENCES.md#terminator-gap-normalized
- externals/prettier/css/stylefmt-repo/at-media/at-media.css (💥, 95.24%)
  - crates/oxc_formatter_css/DIVERGENCES.md#terminator-gap-normalized
- externals/prettier/css/stylefmt-repo/cssnext-example/cssnext-example.css (💥, 98.31%)
  - crates/oxc_formatter_css/DIVERGENCES.md#terminator-gap-normalized
- externals/prettier/css/stylefmt-repo/media-queries-ranges/media-queries-ranges.css (💥, 90.91%)
  - crates/oxc_formatter_css/DIVERGENCES.md#terminator-gap-normalized

### Error

- externals/prettier/css/atrule/charset.css: Syntax error: expect token `<string>`, but found `<ident>`
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/css/atrule/import.css: Syntax error: expect token `<ident>`, but found `(`
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/css/attribute/quotes.css: Syntax error: expect token `]`, but found `(`
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/css/combinator/combinator.css: Syntax error: expect token `{`, but found `/`
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/css/comments/selectors.css: Syntax error: simple selector is expected
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/css/custom-properties/emoji.css: Syntax error: declaration at top level is disallowed
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/css/no-semicolon/url.css: Syntax error: URL is expected
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/css/postcss-plugins/postcss-mixins.css: Syntax error: expect token `{`, but found `<unknown>`
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/css/postcss-plugins/postcss-simple-vars.css: Syntax error: declaration at top level is disallowed
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/css/quotes/quotes.css: Syntax error: expect token `{`, but found `<string>`
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/css/selector-list/selectors.css: Syntax error: simple selector is expected
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/css/selector-string/string.css: Syntax error: simple selector is expected
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected

## scss

### Differs from Prettier

- externals/prettier/css/font/font.css (💥, 79.41%)
  - crates/oxc_formatter_css/DIVERGENCES.md#slash-spacing
  - crates/oxc_formatter_css/DIVERGENCES.md#math-function-operator-spacing
- externals/prettier/scss/case/case.scss (💥, 93.67%)
  - crates/oxc_formatter_css/DIVERGENCES.md#scss-at-rule-name-case
- externals/prettier/scss/comments/4594.scss (💥, 83.78%)
  - crates/oxc_formatter_css/DIVERGENCES.md#line-comment-after-comma
- externals/prettier/scss/comments/4878.scss (💥, 89.39%)
  - crates/oxc_formatter_css/DIVERGENCES.md#terminator-gap-normalized
- externals/prettier/scss/comments/at-rule.scss (💥, 87.50%)
  - crates/oxc_formatter_css/DIVERGENCES.md#at-root-line-comment-indent
- externals/prettier/scss/comments/between-decl.scss (💥, 94.12%)
  - crates/oxc_formatter_css/DIVERGENCES.md#declaration-colon-comments
  - crates/oxc_formatter_css/DIVERGENCES.md#block-comment-ending-line
- externals/prettier/scss/comments/custom-properties.scss (💥, 88.89%)
  - crates/oxc_formatter_css/DIVERGENCES.md#declaration-colon-comments
- externals/prettier/scss/comments/lists.scss (💥, 76.92%)
  - crates/oxc_formatter_css/DIVERGENCES.md#line-comment-after-comma
- externals/prettier/scss/comments/maps.scss (💥, 66.67%)
  - crates/oxc_formatter_css/DIVERGENCES.md#line-comment-after-comma
- externals/prettier/scss/comments/variable-declaration.scss (💥, 81.25%)
  - crates/oxc_formatter_css/DIVERGENCES.md#terminator-gap-normalized
- externals/prettier/scss/function/arbitrary-arguments-comment.scss (💥💥, 72.73%)
  - crates/oxc_formatter_css/DIVERGENCES.md#terminator-gap-normalized
- externals/prettier/scss/map/15193.scss (💥✨, 92.86%)
  - crates/oxc_formatter_css/DIVERGENCES.md#terminator-gap-normalized
- externals/prettier/scss/map/comment.scss (💥💥, 87.50%)
  - crates/oxc_formatter_css/DIVERGENCES.md#block-comment-ending-line
- externals/prettier/scss/map/empty-line-after-function.scss (💥💥, 87.50%)
  - crates/oxc_formatter_css/DIVERGENCES.md#line-comment-after-comma
- externals/prettier/scss/map/function-argument/functional-argument.scss (💥, 96.00%)
  - crates/oxc_formatter_css/DIVERGENCES.md#terminator-gap-normalized
- externals/prettier/scss/parens/issue-16594.scss (💥, 71.43%)
  - crates/oxc_formatter_css/DIVERGENCES.md#terminator-gap-normalized
- externals/prettier/scss/trailing-comma/comments.scss (💥💥, 92.31%)
  - crates/oxc_formatter_css/DIVERGENCES.md#terminator-gap-normalized
  - crates/oxc_formatter_css/DIVERGENCES.md#line-comment-after-comma
- externals/prettier/scss/trailing-comma/issue-6356.scss (💥💥, 80.00%)
  - crates/oxc_formatter_css/DIVERGENCES.md#own-line-trailing-comment-keeps-line
- externals/prettier/scss/trailing-comma/issue-6920.scss (💥💥, 66.67%)
  - crates/oxc_formatter_css/DIVERGENCES.md#line-comment-after-comma
- externals/prettier/scss/trailing-comma/list.scss (💥💥, 97.78%)
  - crates/oxc_formatter_css/DIVERGENCES.md#terminator-gap-normalized
- externals/prettier/scss/trailing-comma/variable.scss (💥💥, 50.00%)
  - crates/oxc_formatter_css/DIVERGENCES.md#terminator-gap-normalized
- externals/prettier/scss/variables/postcss-8-improment.scss (💥, 88.24%)
  - crates/oxc_formatter_css/DIVERGENCES.md#custom-property-raw-verbatim

### Error

- externals/prettier/css/custom-properties/emoji.css: Syntax error: declaration at top level is disallowed
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/scss/atrule/for.scss: Syntax error: Sass keyword `to` is expected
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/scss/comments/CRLF.scss: Syntax error: component value is expected
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/scss/math/3945.scss: Syntax error: declaration at top level is disallowed
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/scss/no-semicolon/url.scss: Syntax error: expect token `<string>`, but found `<ident>`
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/scss/parens/parens.scss: Syntax error: component value is expected
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected

## less

### Differs from Prettier

- externals/prettier/css/font/font.css (💥, 79.41%)
  - crates/oxc_formatter_css/DIVERGENCES.md#slash-spacing
  - crates/oxc_formatter_css/DIVERGENCES.md#math-function-operator-spacing
- externals/prettier/less/case/variable.less (💥, 97.18%)
  - crates/oxc_formatter_css/DIVERGENCES.md#less-variable-value-comments
- externals/prettier/less/comments/between-decl.less (💥, 89.19%)
  - crates/oxc_formatter_css/DIVERGENCES.md#declaration-colon-comments
  - crates/oxc_formatter_css/DIVERGENCES.md#block-comment-ending-line
- externals/prettier/less/comments/selectors.less (💥, 88.89%)
  - crates/oxc_formatter_css/DIVERGENCES.md#declaration-colon-comments
- externals/prettier/less/comments/value-lists.less (💥, 76.92%)
  - crates/oxc_formatter_css/DIVERGENCES.md#line-comment-after-comma
- externals/prettier/less/less-test-suite/snippet: tests-config/globalVars/extended.less (💥, 78.26%)
  - crates/oxc_formatter_css/DIVERGENCES.md#trailing-line-comment-print-width
- externals/prettier/less/less-test-suite/snippet: tests-config/namespacing/namespacing-3.less (💥, 98.04%)
  - crates/oxc_formatter_css/DIVERGENCES.md#slash-spacing
- externals/prettier/less/less-test-suite/snippet: tests-config/namespacing/namespacing-functions.less (💥, 97.30%)
  - crates/oxc_formatter_css/DIVERGENCES.md#less-lookup-glue
- externals/prettier/less/less-test-suite/snippet: tests-config/namespacing/namespacing-media.less (💥, 96.15%)
  - crates/oxc_formatter_css/DIVERGENCES.md#less-lookup-glue
- externals/prettier/less/less-test-suite/snippet: tests-unit/color-functions/rgba.less (💥, 82.93%)
  - crates/oxc_formatter_css/DIVERGENCES.md#trailing-line-comment-print-width
- externals/prettier/less/less-test-suite/snippet: tests-unit/comments/comments.less (💥, 99.12%)
  - crates/oxc_formatter_css/DIVERGENCES.md#declaration-colon-comments
- externals/prettier/less/less-test-suite/snippet: tests-unit/comments/comments2.less (💥, 85.00%)
  - crates/oxc_formatter_css/DIVERGENCES.md#commented-as-uncommented
  - crates/oxc_formatter_css/DIVERGENCES.md#less-variable-value-comments
  - crates/oxc_formatter_css/DIVERGENCES.md#line-comment-continuation-indent
- externals/prettier/less/less-test-suite/snippet: tests-unit/extend-chaining/extend-chaining.less (💥, 98.25%)
  - crates/oxc_formatter_css/DIVERGENCES.md#less-extend-statement-break
- externals/prettier/less/less-test-suite/snippet: tests-unit/extend-selector/extend-selector.less (💥, 98.67%)
  - crates/oxc_formatter_css/DIVERGENCES.md#trailing-line-comment-print-width
- externals/prettier/less/less-test-suite/snippet: tests-unit/javascript/javascript.less (💥, 81.01%)
  - crates/oxc_formatter_css/DIVERGENCES.md#less-javascript-verbatim
- externals/prettier/less/less-test-suite/snippet: tests-unit/mixins-guards-default-func/mixins-guards-default-func.less (💥, 99.21%)
  - crates/oxc_formatter_css/DIVERGENCES.md#less-guard-list-inline
- externals/prettier/less/less-test-suite/snippet: tests-unit/mixins-guards/mixins-guards.less (💥, 99.48%)
  - crates/oxc_formatter_css/DIVERGENCES.md#less-guard-list-inline
- externals/prettier/less/less-test-suite/snippet: tests-unit/property-name-interp/property-name-interp.less (💥, 98.28%)
  - crates/oxc_formatter_css/DIVERGENCES.md#less-variable-value-comments
- externals/prettier/less/less-test-suite/snippet: tests-unit/strings/strings.less (💥, 98.68%)
  - crates/oxc_formatter_css/DIVERGENCES.md#less-escaped-string-gap
- externals/prettier/less/less-test-suite/snippet: tests-unit/variables/variables.less (💥, 97.89%)
  - crates/oxc_formatter_css/DIVERGENCES.md#slash-spacing
  - crates/oxc_formatter_css/DIVERGENCES.md#less-escaped-string-gap
- externals/prettier/less/less/less.less (💥, 99.21%)
  - crates/oxc_formatter_css/DIVERGENCES.md#less-extend-statement-break
- externals/prettier/less/parens/2.less (💥, 85.71%)
  - crates/oxc_formatter_css/DIVERGENCES.md#block-comment-ending-line
- externals/prettier/less/postcss-8-improment/test.less (💥, 88.24%)
  - crates/oxc_formatter_css/DIVERGENCES.md#custom-property-raw-verbatim

### Error

- externals/prettier/less/case/case.less: Syntax error: expect token `(`, but found `<ident>`
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/less/comments/in-value.less: Syntax error: expect token `;`, but found `{`
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/less/interpolation/interpolation.less: Syntax error: expect token `<ident>`, but found `@{`
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/less/lookup/lookup-1.less: Syntax error: expect token `;`, but found `<ident>`
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/less/no-semicolon/url.less: Syntax error: expect token `(`, but found `<ident>`
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected
- externals/prettier/less/parens/parens.less: Syntax error: expect token `;`, but found `{`
  - crates/oxc_formatter_css/DIVERGENCES.md#grammar-owner-rejected

## graphql

### Differs from Prettier

- externals/prettier/graphql/string/carriage-return.graphql (💥, 82.35%)
  - crates/oxc_formatter_graphql/DIVERGENCES.md#string-escapes-kept

## yaml

### Differs from Prettier

- externals/prettier/yaml/block-value/snippet: "foo: >+\n" (💥💥💥, 0.00%)
  - crates/oxc_formatter_yaml/DIVERGENCES.md#eof-blank-lines
- externals/prettier/yaml/block-value/snippet: "foo: |+\n" (💥💥💥, 0.00%)
  - crates/oxc_formatter_yaml/DIVERGENCES.md#eof-blank-lines
- externals/prettier/yaml/flow-mapping/comments/key.yml (💥, 43.75%)
  - crates/oxc_formatter_yaml/DIVERGENCES.md#flow-flat-with-newline
- externals/prettier/yaml/mapping/duplicated-keys/flow-mapping.yml (💥, 85.71%)
  - crates/oxc_formatter_yaml/DIVERGENCES.md#blank-lines
- externals/prettier/yaml/spec/spec-example-6-1-indentation-spaces.yml (💥💥, 84.62%)
  - crates/oxc_formatter_yaml/DIVERGENCES.md#flow-comment-position
- externals/prettier/yaml/spec/spec-example-7-20-single-pair-explicit-entry.yml (💥✨, 62.50%)
  - crates/oxc_formatter_yaml/DIVERGENCES.md#flow-flat-with-newline
- externals/prettier/yaml/spec/spec-example-9-4-explicit-documents.yml (💥✨, 83.33%)
  - crates/oxc_formatter_yaml/DIVERGENCES.md#flow-flat-with-newline
- externals/prettier/yaml/yaml-test-suite/snippet: 2G84-4.yaml - Literal modifers (💥, 50.00%)
  - crates/oxc_formatter_yaml/DIVERGENCES.md#eof-blank-lines
- externals/prettier/yaml/yaml-test-suite/snippet: 6HB6.yaml - Spec Example 6.1. Indentation Spaces (💥, 84.62%)
  - crates/oxc_formatter_yaml/DIVERGENCES.md#flow-comment-position
- externals/prettier/yaml/yaml-test-suite/snippet: 9SA2.yaml - Multiline double quoted flow mapping key (💥, 50.00%)
  - crates/oxc_formatter_yaml/DIVERGENCES.md#flow-flat-with-newline
- externals/prettier/yaml/yaml-test-suite/snippet: CT4Q.yaml - Spec Example 7.20. Single Pair Explicit Entry (💥, 25.00%)
  - crates/oxc_formatter_yaml/DIVERGENCES.md#flow-flat-with-newline
- externals/prettier/yaml/yaml-test-suite/snippet: HWV9.yaml - Document-end marker (💥, 66.67%)
  - crates/oxc_formatter_yaml/DIVERGENCES.md#empty-document-end-marker
- externals/prettier/yaml/yaml-test-suite/snippet: K3WX.yaml - Colon and adjacent value after comment on next line (💥, 25.00%)
  - crates/oxc_formatter_yaml/DIVERGENCES.md#flow-flat-with-newline
- externals/prettier/yaml/yaml-test-suite/snippet: NJ66.yaml - Multiline plain flow mapping key (💥, 50.00%)
  - crates/oxc_formatter_yaml/DIVERGENCES.md#flow-flat-with-newline
- externals/prettier/yaml/yaml-test-suite/snippet: UT92.yaml - Spec Example 9.4. Explicit Documents (💥, 66.67%)
  - crates/oxc_formatter_yaml/DIVERGENCES.md#flow-flat-with-newline

## markdown

### Differs from Prettier

- externals/prettier/markdown/blockquote/ignore-code.md (💥✨✨, 99.67%)
  - crates/oxc_formatter_markdown/DIVERGENCES.md#ignored-block-trailing-quote-line
- externals/prettier/markdown/blockquote/notext-end.md (💥💥✨, 94.07%)
  - crates/oxc_formatter_markdown/DIVERGENCES.md#line-shapes
- externals/prettier/markdown/break/wrap.md (💥, 80.00%)
  - crates/oxc_formatter_markdown/DIVERGENCES.md#hard-break-next-line-width
- externals/prettier/markdown/code/0-indent-js.md (💥, 90.00%)
  - apps/oxfmt/DIVERGENCES.md#blank-line-in-text-in-container
- externals/prettier/markdown/code/lwc/lwc.md (💥✨, 90.00%)
  - apps/oxfmt/DIVERGENCES.md#lwc-code-block
- externals/prettier/markdown/commonmark-test-suite/snippet: example-2.md (Tabs) (💥, 0.00%)
  - crates/oxc_formatter_markdown/DIVERGENCES.md#indented-code-tab
- externals/prettier/markdown/commonmark-test-suite/snippet: example-412.md (Emphasis and strong emphasis) (💥, 0.00%)
  - crates/oxc_formatter_markdown/DIVERGENCES.md#stray-delimiters
- externals/prettier/markdown/splitCjkText/chinese-japanese.md (💥, 78.79%)
  - crates/oxc_formatter_markdown/DIVERGENCES.md#cj-adjacent-space-wraps
- externals/prettier/markdown/splitCjkText/cjkMixed.md (💥, 36.36%)
  - crates/oxc_formatter_markdown/DIVERGENCES.md#cj-line-break
- externals/prettier/markdown/splitCjkText/space.md (💥, 0.00%)
  - crates/oxc_formatter_markdown/DIVERGENCES.md#cj-adjacent-space-wraps
- externals/prettier/markdown/splitCjkText/symbolSpaceNewLine.md (💥, 81.36%)
  - crates/oxc_formatter_markdown/DIVERGENCES.md#cj-line-break

## html

### Differs from Prettier

- externals/prettier/html/basics/broken-html.html (💥, 88.89%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#unclosed-at-end
- externals/prettier/html/basics/with-colon.html (💥, 98.37%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#prefixed-script-style
- externals/prettier/html/js/something-else.html (💥, 50.00%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#verbatim-embedded-body
- externals/prettier/html/multiparser/unknown/unknown-lang.html (💥, 50.00%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#verbatim-embedded-body
- externals/prettier/html/prettier_ignore/unclosed2.html (💥, 66.67%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#unclosed-at-end
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#omitted-end-tag
- externals/prettier/html/script/script.html (💥, 95.12%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#verbatim-embedded-body
- externals/prettier/html/svg/embeded/svg.html (💥✨, 72.41%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#verbatim-embedded-body
- externals/prettier/html/svg/embeded/svg.svg (💥✨, 64.29%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#verbatim-embedded-body
- externals/prettier/html/tags/tags.html (💥✨✨✨, 99.82%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#script-display-none
- externals/prettier/html/tags/tags2.html (💥💥✨✨, 97.17%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#dialog-out-of-flow
- externals/prettier/html/whitespace/snippet: `U+2005` should indent like `U+005F` not like `U+0020` (💥, 42.86%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#verbatim-embedded-body
- externals/prettier/misc/embedded-language-formatting/in-html/test.html (💥✨, 71.43%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#verbatim-embedded-body

## angular-html

### Differs from Prettier

- externals/prettier/angular/angular/angularjs.html (💥💥💥💥💥, 54.99%)
  - apps/oxfmt/DIVERGENCES.md#js-in-angular-angularjs-attributes-as-written
- externals/prettier/angular/angular/attributes.component.html (💥💥💥💥💥, 80.14%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#angular-i18n-content-as-written
  - crates/oxc_formatter/DIVERGENCES.md#single-level-member-no-break
  - apps/oxfmt/DIVERGENCES.md#js-in-angular-root-chain-not-indented
  - apps/oxfmt/DIVERGENCES.md#js-in-angular-action-without-parens
- externals/prettier/angular/angular/interpolation.component.html (💥💥💥💥💥, 97.97%)
  - apps/oxfmt/DIVERGENCES.md#js-in-angular-root-chain-not-indented
- externals/prettier/angular/angular/ng-model-options.html (💥💥💥💥💥, 8.00%)
  - apps/oxfmt/DIVERGENCES.md#js-in-angular-angularjs-attributes-as-written
- externals/prettier/angular/angular/real-world.component.html (💥💥💥💥💥, 99.75%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#omitted-end-tag
  - apps/oxfmt/DIVERGENCES.md#js-in-angular-root-chain-not-indented
  - apps/oxfmt/DIVERGENCES.md#js-in-angular-action-without-parens
- externals/prettier/angular/bracket-same-line/angularjs.html (💥💥, 73.08%)
  - apps/oxfmt/DIVERGENCES.md#js-in-angular-action-without-parens
  - apps/oxfmt/DIVERGENCES.md#js-in-angular-angularjs-attributes-as-written
- externals/prettier/angular/control-flow/after-close-tag.html (💥, 90.32%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#angular-glued-block-markers
- externals/prettier/angular/control-flow/chid.html (💥, 62.50%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#angular-glued-block-markers
- externals/prettier/angular/control-flow/for.html (💥, 85.22%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#interpolation-element-as-text
  - apps/oxfmt/DIVERGENCES.md#interpolation-own-group
  - apps/oxfmt/DIVERGENCES.md#js-in-angular-unread-code-as-written
- externals/prettier/angular/control-flow/ignore.html (💥, 89.66%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#angular-ignored-block-chain
- externals/prettier/angular/control-flow/multiple-switch-cases.html (💥, 98.31%)
  - apps/oxfmt/DIVERGENCES.md#js-in-angular-reserved-word-as-written
- externals/prettier/angular/expression/logical-expressions.html (💥, 91.43%)
  - apps/oxfmt/DIVERGENCES.md#js-in-angular-root-chain-not-indented
- externals/prettier/angular/icu-expression/basic-plural-01.html (💥, 36.36%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#angular-i18n-content-as-written
- externals/prettier/angular/icu-expression/basic-plural-02.html (💥, 31.58%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#angular-i18n-content-as-written
- externals/prettier/angular/icu-expression/basic-plural-03.html (💥, 9.52%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#angular-i18n-content-as-written
- externals/prettier/angular/icu-expression/basic-plural-04.html (💥, 20.00%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#angular-i18n-content-as-written
- externals/prettier/angular/icu-expression/basic-select-01.html (💥, 57.14%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#angular-i18n-content-as-written
- externals/prettier/angular/icu-expression/basic-select-02.html (💥, 20.00%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#angular-i18n-content-as-written
- externals/prettier/angular/icu-expression/combination-01.html (💥, 25.00%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#angular-i18n-content-as-written
- externals/prettier/angular/let-declaration/valid-from-tokenizer-test.html (💥, 95.24%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#angular-glued-block-markers
- externals/prettier/angular/template-literal/template-literal.html (💥, 88.89%)
  - apps/oxfmt/DIVERGENCES.md#js-in-angular-action-without-parens
- externals/prettier/angular/trailing-comma/trailing-comma.html (💥💥💥, 92.78%)
  - apps/oxfmt/DIVERGENCES.md#js-in-angular-action-without-parens
- externals/prettier/angular/upper-case/upper-case-html-tag.html (💥, 0.00%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#angular-upper-case-html-after-doctype

## vue

### Differs from Prettier

- externals/prettier/vue/event-binding/assignment.vue (💥, 55.88%)
  - apps/oxfmt/DIVERGENCES.md#js-in-vue-handler-lone-statement
- externals/prettier/vue/event-binding/function-expression-ts.vue (💥, 64.29%)
  - apps/oxfmt/DIVERGENCES.md#js-in-vue-handler-statements
- externals/prettier/vue/interpolation/bitwise-or-operator.vue (💥, 68.75%)
  - apps/oxfmt/DIVERGENCES.md#js-in-vue-bitwise-or
- externals/prettier/vue/interpolation/double-brace-string.vue (💥, 60.00%)
  - apps/oxfmt/DIVERGENCES.md#js-in-vue-interpolation-ends-at-first-close
- externals/prettier/vue/interpolation/ng-non-bindable.vue (💥, 0.00%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#interpolation-element-as-text
- externals/prettier/vue/multiparser/snippet: non-space (💥, 0.00%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#vue-block-unicode-whitespace
- externals/prettier/vue/multiparser/unknown/unknown.vue (💥✨✨, 85.56%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#verbatim-embedded-body
- externals/prettier/vue/ts-expression/filter.vue (💥, 64.29%)
  - apps/oxfmt/DIVERGENCES.md#js-in-vue-bitwise-or
- externals/prettier/vue/vue-3/script-setup.vue (💥, 71.43%)
  - apps/oxfmt/DIVERGENCES.md#js-in-vue-removed-attributes-as-written
- externals/prettier/vue/vue-3/style-variables.vue (💥, 71.43%)
  - apps/oxfmt/DIVERGENCES.md#js-in-vue-removed-attributes-as-written
- externals/prettier/vue/vue/attributes.vue (💥💥💥, 96.69%)
  - apps/oxfmt/DIVERGENCES.md#js-in-vue-removed-attributes-as-written
  - apps/oxfmt/DIVERGENCES.md#js-in-vue-handler-statements
  - apps/oxfmt/DIVERGENCES.md#js-in-vue-handler-lone-statement
  - apps/oxfmt/DIVERGENCES.md#js-in-vue-trailing-line-comment
- externals/prettier/vue/vue/filter.vue (💥💥💥, 60.53%)
  - apps/oxfmt/DIVERGENCES.md#js-in-vue-bitwise-or
- externals/prettier/vue/vue/interpolations.vue (💥💥💥, 75.00%)
  - crates/oxc_formatter_htmlish/DIVERGENCES.md#verbatim-embedded-body
- externals/prettier/vue/vue/slot-ts.vue (💥💥💥, 92.31%)
  - apps/oxfmt/DIVERGENCES.md#js-in-vue-removed-attributes-as-written
