# Known divergences

Admission reasons and rules: see `crates/oxc_formatter_core/FORMATTER_POLICY.md` "Known divergences".

## ts-in-vue-generic-trailing-comma

- Why: uniform-rule (embedded script formats like its standalone file)
- Pin: `conformance/fixtures/js-in-vue/generic-trailing-comma.vue`
- Conformance:
  - `externals/vue-vben-admin/effects/common-ui/src/components/api-component/api-component.vue`

```vue
<!-- input -->
<script setup lang="ts">
const getComponentRef = <T = any,>() => componentRef.value as T;
</script>

<!-- ours -->
<script setup lang="ts">
const getComponentRef = <T = any>() => componentRef.value as T;
</script>

<!-- prettier -->
<script setup lang="ts">
const getComponentRef = <T = any,>() => componentRef.value as T;
</script>
```

A ts-in-vue script formats exactly like plain `.ts`: the disambiguating trailing comma in `<T,>` is only
required where JSX is possible (`.tsx`, `.mts`/`.cts`). Prettier keeps it in ts-in-xxx embeds but removes it
in ts-in-md and plain `.ts` — one rule over that internal inconsistency, the same one css-in-js and gql-in-js follow.

## js-in-vue-for-alias-as-params

- Why: invariant
- Pin: `conformance/fixtures/js-in-vue/for-alias-commas.vue`

```vue
<!-- input -->
<template>
  <li v-for="(item = 'a, b', i) in items">x</li>
  <li v-for="(item /* a, b */, i) in items">x</li>
</template>

<!-- ours -->
<template>
  <li v-for="(item = 'a, b', i) in items">x</li>
  <li v-for="(item /* a, b */, i) in items">x</li>
</template>

<!-- prettier -->
<template>
  <li v-for="(item = 'a,b', i) in items">x</li>
  <li v-for="(item /* a,b */, i) in items">x</li>
</template>
```

`v-for`'s alias formats as the params it is, its strings and comments as written, as `v-slot`'s do.
Prettier splits it at its last commas as Vue does, and joins the trimmed parts with `,`, which drops the spaces around a comma in a string or a comment.
Vue splits there too, and compiles neither (`@vue/compiler-dom` 3.5.45: `Error parsing JavaScript expression`).
The comment Prettier prints is not the user's (`/* a,b */`), which breaks the lossless contract;
the string is uniform-rule (same construct, same output: a default value in `v-slot`'s params).

## js-in-vue-for-alias-in-of-as-written

- Why: semantics (Vue splits `v-for` at the first `in` / `of` with whitespace around it)
- Pin: `conformance/fixtures/js-in-vue/for-alias-in-of.vue`

```vue
<!-- input -->
<template>
  <li v-for="({ a = 'k'in o }) in items">x</li>
  <li v-for="({ a=of }) in items">x</li>
</template>

<!-- ours -->
<template>
  <li v-for="({ a = 'k'in o }) in items">x</li>
  <li v-for="({ a=of }) in items">x</li>
</template>

<!-- prettier -->
<template>
  <li v-for="{ a = 'k' in o } in items">x</li>
  <li v-for="{ a = of } in items">x</li>
</template>
```

A `v-for` whose alias holds the word `in` or `of` prints as written.
Formatting spaces an `in` operator or an `of` name in a default value, where Vue's split (`parseForExpression`) then reads the operator:
Prettier's output reads as the alias `{ a = 'k'`, which does not compile (`@vue/compiler-dom` 3.5.45: `Error parsing JavaScript expression`).
The word in a string or a comment counts too, and prints as written for nothing.

## js-in-vue-bitwise-or

- Why: uniform-rule (same construct, same output: a `&&` chain in the same root)
- Pin: `conformance/fixtures/js-in-vue/bitwise-or.vue`
- Conformance:
  - `externals/prettier/vue/interpolation/bitwise-or-operator.vue`
  - `externals/prettier/vue/ts-expression/filter.vue`
  - `externals/prettier/vue/vue/filter.vue`

```vue
<!-- input -->
<template>
  <p v-if="aaaaaaaaaaaaaaaaaaaa | bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb | cccccccccccccccccccccccc">{{ value | thisIsARealSuperLongFilterPipe("arg1", arg2) | anotherPipeLongJustForFun }}</p>
</template>

<!-- ours -->
<template>
  <p
    v-if="
      aaaaaaaaaaaaaaaaaaaa |
      bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb |
      cccccccccccccccccccccccc
    "
  >
    {{
      value |
      thisIsARealSuperLongFilterPipe("arg1", arg2) |
      anotherPipeLongJustForFun
    }}
  </p>
</template>

<!-- prettier -->
<template>
  <p
    v-if="
      aaaaaaaaaaaaaaaaaaaa |
        bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb |
        cccccccccccccccccccccccc
    "
  >
    {{
      value
        | thisIsARealSuperLongFilterPipe("arg1", arg2)
        | anotherPipeLongJustForFun
    }}
  </p>
</template>
```

A `|` in a template expression formats as the bitwise OR it is to Vue 3, as any operator does there:
each `|` ends its line, and its chain does not indent under the host's delimiters, as a `&&` chain does (and as `|` and `&&` print alike in a `<script>`).
Vue 3 removed Vue 2's filters (`@vue/compiler-dom` 3.5.45 compiles `{{ a | f }}` to `a | f`);
Prettier still reads `{{ }}`'s and a binding's `|` as filters, starting each line with `|`, and indents every `|` chain there.
A migration build (`@vue/compat`'s `COMPILER_FILTERS`) still reads them as filters, which compile the same either way: only the line breaks differ.

## js-in-vue-numeric-keys-unquoted

- Why: uniform-rule (same construct, same output: an object key in the `<script>` of a JS file; prettier/prettier#10127)
- Pin: `conformance/fixtures/js-in-vue/numeric-keys-unquoted.vue`

```vue
<!-- input -->
<template>
  <p :b="{ '1': 1, 'b': 2 }">{{ { '0': 'x' }[0] }}</p>
</template>

<script>
const b = { '1': 1 };
</script>

<!-- ours -->
<template>
  <p :b="{ 1: 1, b: 2 }">{{ { 0: "x" }[0] }}</p>
</template>

<script>
const b = { 1: 1 };
</script>

<!-- prettier -->
<template>
  <p :b="{ '1': 1, b: 2 }">{{ { "0": "x" }[0] }}</p>
</template>

<script>
const b = { 1: 1 };
</script>
```

A template expression of a JS file unquotes a numeric key under `quoteProps: "as-needed"`, as its `<script>` does;
Prettier unquotes only an identifier key there, a numeric key only in the `<script>`.

## js-in-vue-removed-attributes-as-written

- Why: semantics (Vue 3 passes `slot-scope` to the element as a string, which formatting changes)
- Pin: `conformance/fixtures/js-in-vue/removed-attributes-as-written.vue`
- Conformance:
  - `externals/prettier/vue/vue/attributes.vue`
  - `externals/prettier/vue/vue/slot-ts.vue`
  - `externals/prettier/vue/vue-3/script-setup.vue`
  - `externals/prettier/vue/vue-3/style-variables.vue`

```vue
<!-- input -->
<script setup="  {row}  "></script>
<style vars="  {color}  "></style>
<template>
  <C slot-scope="  {row}  ">x</C>
</template>

<!-- ours -->
<script setup="  {row}  "></script>
<style vars="  {color}  "></style>
<template>
  <C slot-scope="  {row}  ">x</C>
</template>

<!-- prettier -->
<script setup="{ row }"></script>
<style vars="{ color }"></style>
<template>
  <C slot-scope="{ row }">x</C>
</template>
```

`slot-scope`, Vue 2's slot props, and `<script setup="…">` / `<style vars="…">` of Vue 3's early RFCs, which Vue 3 removed, print as written, as any plain attribute does.
Vue 3 passes `slot-scope` to the element as a string (`@vue/compiler-dom` 3.5.45: `slot-scope="  {row}  "` is `"  {row}  "`), which Prettier's formatting changes;
it reads neither value of `setup` and `vars` (`@vue/compiler-sfc` 3.5.45 compiles `<script setup>` the same whatever the value), which Prettier formats as JS.

## js-in-vue-v-pre-as-written

- Why: semantics (Vue renders a `v-pre` element and its content as written)
- Pin: `conformance/fixtures/js-in-vue/v-pre-as-written.vue`

```vue
<!-- input -->
<template>
  <div v-pre :a="b+c">{{a+b}} <span @click="x+y">{{c}}</span></div>
  <p v-pre:arg>{{a+b}}</p>
</template>

<!-- ours -->
<template>
  <div v-pre :a="b+c">{{a+b}} <span @click="x+y">{{c}}</span></div>
  <p v-pre:arg>{{a+b}}</p>
</template>

<!-- prettier -->
<template>
  <div v-pre :a="b + c">
    {{ a + b }} <span @click="x + y">{{ c }}</span>
  </div>
  <p v-pre:arg>{{ a + b }}</p>
</template>
```

In a `v-pre` element and its content, `{{ }}` is text and a directive a plain attribute, as Vue's compiler reads them:
they print as written, and lay out as text and attributes do.
`v-pre:arg` and `v-pre.mod` are `v-pre` too: Vue reads a directive by its name (`pre`), and renders `{{a+b}}` as written.
Prettier formats them, which changes what renders (`{{ a + b }}`) and the attribute values (`:a` is `b + c`), as `@vue/compiler-dom` 3.5.45 compiles them.

## js-in-vue-interpolation-ends-at-first-close

- Why: uniform-rule (a `{{ }}` ends where its dialect's compiler ends it: Vue's at the first `}}`, Angular's past a `}}` in a string literal; prettier/prettier#20117)
- Pin: `conformance/fixtures/js-in-vue/interpolation-ends-at-first-close.vue`
- Conformance:
  - `externals/prettier/vue/interpolation/double-brace-string.vue`

```vue
<!-- input -->
<template>
  <div>{{"{{first}} / {{second}} files selected"}}</div>
</template>

<!-- ours -->
<template>
  <div>{{"{{first}} / {{ second }} files selected"}}</div>
</template>

<!-- prettier -->
<template>
  <div>{{ "{{first}} / {{second}} files selected" }}</div>
</template>
```

Vue's compiler ends a `{{ }}` at the first `}}`, inside a string literal too (`@vue/compiler-sfc` 3.5.25):
the template above is `{{"{{first}}`, text, `{{second}}` and text, and does not compile (`Unterminated string constant`).
We split it as Vue does and format each part as Vue reads it: the broken `{{ }}` as written, `{{second}}` as code.
Angular's compiler reads past a `}}` in a string literal, and so does the Angular dialect.
Prettier reads past it in Vue too since #20117 (a fix for Angular, prettier/prettier#18939); its output does not compile either.

## js-in-vue-handler-statements

- Why: semantics (Vue reads an event handler holding a `;` as statements, and one without as an expression; prettier/prettier#14270)
- Pin: `conformance/fixtures/js-in-vue/handler-statements-semi-false.vue`
- Conformance:
  - `externals/prettier/vue/event-binding/function-expression-ts.vue`
  - `externals/prettier/vue/vue/attributes.vue`

```vue
<!-- input (semi: false) -->
<template>
  <button @click="count++; if (a) { b(); c() }"></button>
</template>

<!-- ours -->
<template>
  <button
    @click="
      count++;
      if (a) {
        b()
        c()
      }
    "
  ></button>
</template>

<!-- prettier -->
<template>
  <button
    @click="
      count++
      if (a) {
        b()
        c()
      }
    "
  ></button>
</template>
```

Under `semi: false`, `;` still separates an event handler's top-level statements, all but after the last,
and ends a lone one (`if (a) b();`); the statements in them follow `semi`.
Vue's compiler reads a handler as statements when its value holds a `;` (`exp.content.includes(';')`), wrapped in braces, and as an expression otherwise:
Prettier drops every `;`, and the statements no longer compile (`@vue/compiler-dom` 3.5.45: `Error parsing JavaScript expression`).
Under `semi: true` both print the statements' own `;` (a known gap: `crates/oxc_formatter/AGENTS.md` "js-in-xxx").

```vue
<!-- input (any semi) -->
<button @focus="if (a) b()"></button>

<!-- ours -->
<button @focus="if (a) b()"></button>

<!-- prettier -->
<button @focus="if (a) b();"></button>
```

Statements without a `;` print as written: Vue reads them as an expression, which does not compile, and the `;` Prettier adds makes them compile.

```vue
<!-- input (any semi) -->
<button @focus="; /* c */"></button>

<!-- ours -->
<button @focus="; /* c */"></button>

<!-- prettier -->
<button @focus="/* c */"></button>
```

A handler of nothing but comments and `;` prints as written: without its `;`, Vue reads the comment as an expression, which does not compile.

```vue
<!-- input -->
<button @keyup="function () { return 1 }"></button>
<button @keyup="({ a() { b(); c() } }).a()"></button>

<!-- ours -->
<button
  @keyup="
    (function () {
      return 1;
    })
  "
></button>
<button
  @keyup="
    ({
      a() {
        b();
        c();
      },
    }).a()
  "
></button>

<!-- prettier -->
<button
  @keyup="
    function () {
      return 1;
    }
  "
></button>
<button
  @keyup="
    {
      a() {
        b();
        c();
      },
    }.a()
  "
></button>
```

A handler expression starts a statement, as an expression statement does: a leading `function`, `{`, `class` or `let[`, and an object pattern's assignment, print in parens.
Its bodies may print a `;` (`return 1;`), and Vue reads statements there:
a `function` begins a declaration (one without a name does not compile, a named one declares a function the click never calls),
and a `{` a block. Prettier drops the parens, and the handler no longer compiles.
An arrow function reads as itself either way.
A handler whose code holds a `;` already and starts so (`function () { a(); }`) prints as written:
Vue reads it as statements, which do not compile, and the parens would make it compile.
vue-tsc reads a `function` in parens otherwise, and the compiler wins (`crates/oxc_formatter_htmlish/AGENTS.md` "What Vue reads").

## js-in-vue-handler-lone-statement

- Why: semantics (Vue returns a handler's value only when its code holds no `;`, and vue-tsc types it; oxc#24361)
- Pin: `conformance/fixtures/js-in-vue/handler-lone-statement.vue`
- Conformance:
  - `externals/prettier/vue/event-binding/assignment.vue`
  - `externals/prettier/vue/vue/attributes.vue`

```vue
<!-- input (any semi) -->
<template>
  <button @click="a = !a;"></button>
</template>

<!-- ours -->
<template>
  <button @click="a = !a;"></button>
</template>

<!-- prettier -->
<template>
  <button @click="a = !a"></button>
</template>
```

An event handler's lone expression statement keeps its `;`, whatever `semi` says.
Vue's compiler reads `a = !a;` as statements and `a = !a` as an expression (DIVERGENCES.md#js-in-vue-handler-statements):
both run the same, but only the expression returns its value, whose rejected promise Vue reports
(`$event => { a = !a; }`, `$event => (a = !a)`; `@vue/compiler-dom` 3.5.45).
vue-tsc reads it so too, and types the value (`@vue/language-core` 3.3.14):
for a prop typed `() => void | Promise<void>`, `a = !a` does not type-check (`TS2322: Type '($event?: undefined) => boolean' is not assignable to type '() => void | Promise<void>'`).
Prettier keeps the `;` of a reference only (`foo.bar;`, which Vue calls without it).

## tsx-in-vue-template-expressions

- Why: uniform-rule (same construct, same output: a template expression of a `lang="ts"` file, which Prettier parses as TS)
- Pin: `conformance/fixtures/js-in-vue/template-expression-tsx.vue`

```vue
<!-- input -->
<script setup lang="tsx">
const a = <div />;
</script>

<template>
  <p>{{ (value  as  Item).name }}</p>
</template>

<!-- ours -->
<script setup lang="tsx">
const a = <div />;
</script>

<template>
  <p>{{ (value as Item).name }}</p>
</template>

<!-- prettier -->
<script setup lang="tsx">
const a = <div />;
</script>

<template>
  <p>{{ (value  as  Item).name }}</p>
</template>
```

A Vue file whose `<script>` is TSX has its template expressions parsed as TSX, as Vue's compiler reads them (`lang === 'ts' || lang === 'tsx'`).
Prettier parses them as TS only for `lang="ts"`, and as JS for `lang="tsx"`, so it leaves TS syntax there as written.

## js-in-vue-tailwind-functions

- Why: uniform-rule (same construct, same output: a `tailwindFunctions` call in a `<script>`, and in `v-if` of a JS file)
- Pin: `conformance/fixtures/js-in-vue/sort-tailwindcss-functions/every-template-expression.vue`

```vue
<!-- input: { sortTailwindcss: { functions: ["clsx"] } } -->
<script setup lang="ts">
const a = clsx("p-4 flex");
</script>

<template>
  <p v-if="clsx('p-4 flex')">{{ clsx("p-4 flex") }}</p>
  <p :title="clsx('p-4 flex')" @click="f(clsx('p-4 flex'))" />
</template>

<!-- ours -->
<script setup lang="ts">
const a = clsx("flex p-4");
</script>

<template>
  <p v-if="clsx('flex p-4')">{{ clsx("flex p-4") }}</p>
  <p :title="clsx('flex p-4')" @click="f(clsx('flex p-4'))" />
</template>

<!-- prettier (prettier-plugin-tailwindcss) -->
<script setup lang="ts">
const a = clsx("flex p-4");
</script>

<template>
  <p v-if="clsx('p-4 flex')">{{ clsx("p-4 flex") }}</p>
  <p :title="clsx('p-4 flex')" @click="f(clsx('p-4 flex'))" />
</template>
```

A listed function's classes sort in every template expression, as in the file's `<script>`.
prettier-plugin-tailwindcss sorts them only in some, by which parser Prettier picks:
`v-if`, an `@click` expression and `v-for` of a JS file, none in a TS file.
What the attributes sort (`class`, `:class`, a listed `attributes`) is the same.

## js-in-vue-trailing-line-comment

- Why: semantics (Prettier's output adds the comment's words as attributes of the element)
- Pin: `conformance/fixtures/js-in-vue/trailing-line-comment.vue`
- Conformance:
  - `externals/prettier/vue/vue/attributes.vue`

```vue
<!-- input -->
<template>
  <li v-for="item   in items // c">x</li>
  <a :a="{ b } // c" :b="x  +  y // c" />
  <p>{{ a  +  b // c }}</p>
</template>

<!-- ours -->
<template>
  <li v-for="item   in items // c">x</li>
  <a :a="{ b } // c" :b="x  +  y // c" />
  <p>{{ a  +  b // c }}</p>
</template>

<!-- prettier -->
<template>
  <li
    v-for="item in items" // c
  >
    x
  </li>
  <a
    :a="{ b }" // c
    :b="
      x + y // c
    "
  />
  <p>
    {{
      a + b // c
    }}
  </p>
</template>
```

A Vue `{{ }}` or directive value whose code ends in a line comment keeps what Vue reads of it:
Vue puts the code in its output up to the value's end, so the comment comments out what follows there,
unless a line break closes it first (`@vue/compiler-dom` 3.5.45 fails to compile `:a="b // c"`, and compiles `:a="b // c⏎"`).
- Closed by a line break the value ends with, the value is formatted on its own lines, the comment closed before the quote;
  so is one other comments follow (`{ b } // c⏎/* d */`).
- Not closed, it prints as written. So does every `{{ }}` and `v-for`'s source, whose code Vue trims first,
  and `v-for`'s alias, whose comment would move past `in` and the source.

A comment followed by more code (`{ a, // c⏎ b }`) is formatted as anywhere.
Prettier prints a comment that ends a value hugging the quotes (an object, `v-for`, slot props) past the `"`,
which Vue reads as attributes `//` and `c` (`Illegal '/' in tags`);
it puts the others on their own lines, which makes a binding compile where it did not.

## js-in-vue-top-level-sequence-as-written

- Why: semantics (Vue reads a top-level `a, b` as more than one value, which the added parens make one)
- Pin: `conformance/fixtures/js-in-vue/top-level-sequence.vue`

```vue
<!-- input -->
<template>
  <p :class="a,b" v-show="a,b">{{ a,b }}</p>
  <p :class="(a),b">{{ (a,b),c }}</p>
</template>

<!-- ours -->
<template>
  <p :class="a,b" v-show="a,b">{{ a,b }}</p>
  <p :class="(a),b">{{ (a,b),c }}</p>
</template>

<!-- prettier -->
<template>
  <p :class="(a, b)" v-show="(a, b)">{{ (a, b) }}</p>
  <p :class="(a, b)">{{ ((a, b), c) }}</p>
</template>
```

A Vue `{{ }}` or directive value that is a sequence expression in no parens prints as written.
Vue puts the code in its output as written (`@vue/compiler-dom` 3.5.45), where `a, b` is not one value:
- `{{ }}`, `v-text`, `:class`, `:style` and `v-bind` pass it as two arguments (`toDisplayString(a, b)`), and use `a`;
- `v-show` and a custom directive take `b` as the directive's argument (`[vShow, a, b]`);
- `v-for`'s source, `v-memo`, a bound attribute and `v-html` fail (`renderList(a, b, fn)`, `{ x: a, b }`).

Prettier prints it in parens, which makes it the one value `b`, or makes the code compile where it did not.
In parens, it is one value, and formats as Prettier does (`(a, b)`):
the source's (`{{ (a,b) }}`), or Vue's own, around `v-if`, `v-else-if` and an event handler's expression (`$event => (…)`).

## interpolation-in-broken-parent

- Why: uniform-rule (same construct, same output: `{{ }}` in a `<div>`; prettier/prettier#11406)
- Pin: `conformance/fixtures/js-in-vue/interpolation-in-broken-parent.vue`
- Conformance:
  - `externals/bitwarden-license-web/pam/rotation/managed-credentials/rotation-history.component.html`
  - `externals/bitwarden-license-web/pam/rotation/managed-credentials/rotation-job-drawer/rotation-job-drawer.component.html`

```vue
<!-- input -->
<template>
  <ul>
    {{ item }}
  </ul>
  <select>{{ selected }}</select>
</template>

<!-- ours -->
<template>
  <ul>
    {{ item }}
  </ul>
  <select>
    {{ selected }}
  </select>
</template>

<!-- prettier -->
<template>
  <ul>
    {{
      item
    }}
  </ul>
  <select>
    {{
      selected
    }}
  </select>
</template>
```

`{{ }}` (Vue's and Angular's) keeps its expression on its line when it fits, in an element that puts each child on its own line
(`ul`, `ol`, `select`, `display: table*`: Angular's `<caption>` too) as in any other.
Prettier lays out such children in the parent's group, which always breaks, so its interpolation always breaks too.

## interpolation-own-group

- Why: invariant
- Pin: `conformance/fixtures/js-in-vue/interpolation-own-group.vue`
- Conformance:
  - `externals/prettier/angular/control-flow/for.html` (`first={{ first }}`)

```vue
<!-- input (printWidth: 80) -->
<template>
  <div>
    <div>
      {{ aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa }} &times;
      {{ b }} =
    </div>
  </div>
</template>

<!-- ours -->
<template>
  <div>
    <div>
      {{ aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa }}
      &times; {{ b }} =
    </div>
  </div>
</template>

<!-- prettier -->
<template>
  <div>
    <div>
      {{
        aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa
      }}
      &times; {{ b }} =
    </div>
  </div>
</template>
```

A `{{ }}` in Vue or Angular breaks only when it does not fit on its own, whatever follows it.
Prettier groups it with the separator after it, so a following word that does not fit breaks the `{{ }}` too; the next pass joins it again: not a fixpoint.
Where Prettier's output is a fixpoint (`for.html`, where the separator before it breaks instead), the same rule holds: uniform-rule (same construct, same output: a `{{ }}` a line break follows, which Prettier prints on one line).

## js-in-vue-object-before-double-brace

- Why: semantics (Vue ends `{{ }}` at the first `}}`)
- Pin: `conformance/fixtures/js-in-vue/bracket-spacing-false/interpolation-closing-braces-template-literal.vue`, `conformance/fixtures/js-in-vue/bracket-spacing-false/interpolation-closing-braces.vue`

```vue
<!-- input -->
<template>
  <p>{{ `${ {a: 1} }` }}</p>
</template>

<!-- ours -->
<template>
  <p>{{ `${({ a: 1 })}` }}</p>
</template>

<!-- prettier -->
<template>
  <p>{{ `${{ a: 1 }}` }}</p>
</template>
```

```vue
<!-- input (bracketSpacing: false) -->
<template>
  <p>{{ { a: { b: 1 } } }}</p>
  <p>{{ { ...{ a: 1 } } }}</p>
  <p>{{ { ...!{ a: 1 } } }}</p>
</template>

<!-- ours -->
<template>
  <p>{{ {a: ({b: 1})} }}</p>
  <p>{{ {...({a: 1})} }}</p>
  <p>{{ {...!({a: 1})} }}</p>
</template>

<!-- prettier -->
<template>
  <p>{{ {a: ({b: 1})} }}</p>
  <p>{{ {...{a: 1}} }}</p>
  <p>{{ {...!{a: 1}} }}</p>
</template>
```

In `{{ }}`, an object that would print right before another `}` prints in parens:
a template literal's substitution's, whatever `bracketSpacing` says, and, under `bracketSpacing: false`, an object's (a spread's argument too).
Vue's tokenizer ends the interpolation at the first `}}`, so `{{ {...{a: 1}} }}` no longer compiles (`@vue/compiler-dom` 3.5.45: `Error parsing JavaScript expression`).
Prettier does it for a property's value only.

## js-in-angular-root-chain-not-indented

- Why: uniform-rule (same construct, same output: Vue's `{{ }}`, Angular's `[x]` and a lone expression of `*x`, as Prettier prints them)
- Pin: `conformance/fixtures/js-in-angular/root-chain-not-indented.component.html`
- Conformance:
  - `externals/prettier/angular/angular/attributes.component.html`
  - `externals/prettier/angular/angular/interpolation.component.html`
  - `externals/prettier/angular/angular/real-world.component.html` (`printWidth: 1`)
  - `externals/prettier/angular/expression/logical-expressions.html`
  - `externals/ng-zorro-antd/components/transfer/transfer-list.component.ts`
  - `externals/bitwarden-web/admin-console/organizations/shared/components/collection-dialog/collection-dialog.component.html`
  - `externals/bitwarden-web/billing/organizations/change-plan-dialog.component.html`

```html
<!-- input -->
<p>{{ firstCondition && secondCondition && thirdCondition && fourthCondition && fifthConditionThatIsLong }}</p>
<p [title]="firstCondition && secondCondition && thirdCondition && fourthCondition && fifthConditionThatIsLong"></p>
<p *ngIf="firstCondition && secondCondition && thirdCondition && fourthCondition && fifthConditionThatIsLong; else other"></p>

<!-- ours -->
<p>
  {{
    firstCondition &&
    secondCondition &&
    thirdCondition &&
    fourthCondition &&
    fifthConditionThatIsLong
  }}
</p>
<p
  [title]="
    firstCondition &&
    secondCondition &&
    thirdCondition &&
    fourthCondition &&
    fifthConditionThatIsLong
  "
></p>
<p
  *ngIf="
    firstCondition &&
    secondCondition &&
    thirdCondition &&
    fourthCondition &&
    fifthConditionThatIsLong;
    else other
  "
></p>

<!-- prettier -->
<p>
  {{
    firstCondition &&
      secondCondition &&
      thirdCondition &&
      fourthCondition &&
      fifthConditionThatIsLong
  }}
</p>
<p
  [title]="
    firstCondition &&
    secondCondition &&
    thirdCondition &&
    fourthCondition &&
    fifthConditionThatIsLong
  "
></p>
<p
  *ngIf="
    firstCondition &&
      secondCondition &&
      thirdCondition &&
      fourthCondition &&
      fifthConditionThatIsLong;
    else other
  "
></p>
```

A binary chain at the root of a `{{ }}`, an action (`(click)`) or an expression of `*x` before more of it (`; else x`) does not indent its operands after the first,
as Prettier prints it at the root of Vue's `{{ }}` and `@click`, of a binding (`[title]`) and of a lone expression of `*x`:
the host's delimiters already indent them (as for Vue's `|`: DIVERGENCES.md#js-in-vue-bitwise-or).
Prettier indents it in Angular's `{{ }}` and actions only (an action's in the parens it adds: DIVERGENCES.md#js-in-angular-action-without-parens),
and in `*x` when more follows the expression.

## js-in-angular-assigned-pipe-in-parens

- Why: semantics
- Pin: `conformance/fixtures/js-in-angular/assigned-pipe-in-parens.component.html`

```html
<!-- input -->
<p [x]="items[0] = (value | normalize)"></p>
<p [x]="items[0] = items[1] = (value | normalize)"></p>

<!-- ours -->
<p [x]="items[0] = (value | normalize)"></p>
<p [x]="items[0] = items[1] = (value | normalize)"></p>

<!-- prettier -->
<p [x]="(items[0] = value | normalize)"></p>
<p [x]="(items[0] = items[1] = value | normalize)"></p>
```

A pipe that is an assignment's value prints in parens, as written:
Angular's pipe binds looser than its assignment, so without them it reads as the assignment piped (`(items[0] = value) | normalize`, `@angular/compiler` 22.2.5),
which assigns the value before the pipe.

## js-in-angular-pipe-operand-as-root

- Why: uniform-rule (same construct, same output: the chain without the pipe)
- Pin: `conformance/fixtures/js-in-angular/pipe-operand-as-root.component.html`

```html
<!-- input -->
<p [title]="firstCondition && secondCondition && thirdCondition && fourthCondition && fifthConditionThatIsLong | json"></p>
<p [title]="firstCondition && secondCondition && thirdCondition && fourthCondition && fifthConditionThatIsLong"></p>

<!-- ours -->
<p
  [title]="
    firstCondition &&
    secondCondition &&
    thirdCondition &&
    fourthCondition &&
    fifthConditionThatIsLong | json
  "
></p>
<p
  [title]="
    firstCondition &&
    secondCondition &&
    thirdCondition &&
    fourthCondition &&
    fifthConditionThatIsLong
  "
></p>

<!-- prettier -->
<p
  [title]="
    firstCondition &&
      secondCondition &&
      thirdCondition &&
      fourthCondition &&
      fifthConditionThatIsLong | json
  "
></p>
<p
  [title]="
    firstCondition &&
    secondCondition &&
    thirdCondition &&
    fourthCondition &&
    fifthConditionThatIsLong
  "
></p>
```

A pipe's left side lays out as the same code without the pipe: a binary chain at the root does not indent its operands after the first (DIVERGENCES.md#js-in-angular-root-chain-not-indented).
Prettier indents it when a pipe follows, in a `{{ }}` and a binding (`[title]`) alike.

## js-in-angular-action-without-parens

- Why: uniform-rule (same construct, same output: Vue's `@click`, and Angular's `[x]`, as Prettier prints them; prettier/prettier#5259)
- Pin: `conformance/fixtures/js-in-angular/action-without-side-effect-parens.component.html`
- Conformance:
  - `externals/prettier/angular/angular/attributes.component.html`
  - `externals/prettier/angular/angular/real-world.component.html`
  - `externals/prettier/angular/bracket-same-line/angularjs.html`
  - `externals/prettier/angular/template-literal/template-literal.html`
  - `externals/prettier/angular/trailing-comma/trailing-comma.html`
  - `externals/angular-components/dev-app/input/input-demo.component.html`

```html
<!-- input -->
<button (click)="a && b" (focus)="0" (blur)="{ a: 1 }" (keyup)="a = 1" (keydown)="a()"></button>

<!-- ours -->
<button (click)="a && b" (focus)="0" (blur)="{ a: 1 }" (keyup)="a = 1" (keydown)="a()"></button>

<!-- prettier -->
<button
  (click)="(a && b)"
  (focus)="(0)"
  (blur)="({ a: 1 })"
  (keyup)="a = 1"
  (keydown)="a()"
></button>
```

An action's statement prints as the expression it is, as Prettier prints a Vue handler's and a binding's value.
Prettier wraps one without a side effect (neither an assignment nor a call) in parens, which Angular reads alike, to make a possible mistake visible (`foo == $event`).

## js-in-angular-unsplit-pipe-as-written

- Why: cost
- Pin: `conformance/fixtures/js-in-angular/unsplit-pipe-as-written.component.html`
- Drop when: the parser splits these pipes from the code (`AngularCode::nested`)

```html
<!-- input -->
<p>{{a?b:c|p}}</p>
<p>{{ f(a ? b : c|p) }}</p>
<p>{{ `${a|p}` }}</p>

<!-- ours -->
<p>{{a?b:c|p}}</p>
<p>{{ f(a ? b : c|p) }}</p>
<p>{{ `${a|p}` }}</p>

<!-- prettier -->
<p>{{ a ? b : (c | p) }}</p>
<p>{{ f(a ? b : (c | p)) }}</p>
<p>{{ `${(a | p)}` }}</p>
```

A pipe in a conditional's alternate (at the root too) or in a template literal's `${}` prints as written, as the parser does not split it from the code:
TS reads its `|` as a bitwise or, which Angular does not read.
None was found in about 1400 real templates.
Matching would need the parser to read the alternate's pipe (after the conditional's last `:`) and a template literal's `${}`, which its lexer skips.

## js-in-angular-reserved-word-as-written

- Why: cost
- Pin: `conformance/fixtures/js-in-angular/reserved-word-as-written.component.html`
- Conformance:
  - `externals/prettier/angular/control-flow/multiple-switch-cases.html`

```html
<!-- input -->
<p>{{default()  }}</p>
<p>{{ delete(x)+class }}</p>

<!-- ours -->
<p>{{default()  }}</p>
<p>{{ delete(x)+class }}</p>

<!-- prettier -->
<p>{{ default() }}</p>
<p>{{ delete(x) + class }}</p>
```

Code naming a JS reserved word prints as written: Angular reads it as a name (its keywords are only 14), and the code is formatted as TS, which does not parse it.
A pipe's name formats (`a | default: b`): the code holds it as a string (`JsEmbeddedIn::pipes`).
Matching would need the names replaced before the TS parse:
the parser would have to know JS's reserved words to find them, for code real templates rarely hold (a `delete(…)` mostly).

## js-in-angular-for-let-formatted

- Why: uniform-rule (same construct, same output: the other parameters of `@for`)
- Pin: `conformance/fixtures/js-in-angular/for-let-formatted.component.html`

```html
<!-- input -->
@for (item of items;track item.id;let e=$even,o=$odd) {
  {{ item }}
}

<!-- ours -->
@for (item of items; track item.id; let e = $even, o = $odd) {
  {{ item }}
}

<!-- prettier -->
@for (item of items; track item.id; let e=$even,o=$odd) {
  {{ item }}
}
```

`@for`'s `let` aliases format, as its other parameters do.
Prettier prints them as written.

## js-in-angular-defer-parameters-formatted

- Why: uniform-rule (same construct, same output: `@if`'s parameters)
- Pin: `conformance/fixtures/js-in-angular/defer-parameters-formatted.component.html`

```html
<!-- input (printWidth: 100) -->
@defer (on viewport({trigger: t,rootMargin: '10px'}); prefetch when isReady&&loaded) {
  <p>x</p>
}
@defer (on viewport({
    trigger: t,
  }); hydrate on hover) {
  <p>x</p>
}
@defer (on   idle ,timer( 500ms ) ;prefetch   on  interaction( btn ),; hydrate   never) {
  <p>x</p>
}

<!-- ours -->
@defer (on viewport({ trigger: t, rootMargin: "10px" }); prefetch when isReady && loaded) {
  <p>x</p>
}
@defer (
  on viewport({
    trigger: t,
  });
  hydrate on hover
) {
  <p>x</p>
}
@defer (on idle, timer(500ms); prefetch on interaction(btn); hydrate   never) {
  <p>x</p>
}

<!-- prettier -->
@defer (on viewport({trigger: t,rootMargin: '10px'}); prefetch when isReady&&loaded) {
  <p>x</p>
}
@defer (on viewport({
    trigger: t,
  }); hydrate on hover) {
  <p>x</p>
}
@defer (on   idle ,timer( 500ms ); prefetch   on  interaction( btn ),; hydrate   never) {
  <p>x</p>
}
```

`@defer`'s `when` expressions and `viewport` options format, as `@if`'s parameters do: Angular's compiler reads both as expressions.
An object keeps its lines as `objectWrap` says, so one written over several breaks the parameters, as it does `@if`'s.
The `on` triggers print as Angular's compiler splits them (`OnTriggerParser`): `, ` between them, each parameter from its first token to its last
(as written inside: `timer(500 ms)` is no time), the keywords one space apart; a parameter it does not split so prints as written (`hydrate never`).
Prettier prints `@defer`'s parameters as written.
Under `embeddedLanguageFormatting: off`, or where an expression in them does not format, the parameters print as written
(crates/oxc_formatter_htmlish/DIVERGENCES.md#angular-multiline-as-written-width).

## js-in-angular-unread-code-as-written

- Why: uniform-rule (code Angular's compiler does not read prints as written)
- Pin: `conformance/fixtures/js-in-angular/unread-code-as-written.component.html`
- Conformance:
  - `externals/prettier/angular/control-flow/for.html`

```html
<!-- input -->
<p>{{   a  b   }}</p>
@if (a   b) {
  x
}
@for (let   item of items;index as i) {
  x
}
@let = 1;

<!-- ours -->
<p>{{   a  b   }}</p>
@if (a   b) {
  x
}
@for (let   item of items; index as i) {
  x
}
@let = 1;

<!-- prettier -->
<p>{{   a  b   }}</p>
@if (a; b) {
  x
}
@for (let item of items; index as i) {
  x
}
@let  = 1;
```

A block's parameters Angular's compiler does not read print as written, each trimmed, and a `@let` it does not read (no name), as a `{{ }}` it does not read prints as written, in Prettier too.
`@for (let item of items)` is an `*ngFor`'s value, not `@for`'s parameters (`item of items`, `track …`, `let a = $index`).
Prettier reads such a `@for`'s as an `*ngFor`'s value, and an `@if`'s in a way of its own (`a; b`).

## js-in-angular-binding-comment-in-quotes

- Why: uniform-rule (comment position kept)
- Pin: `conformance/fixtures/js-in-angular/binding-comment-in-quotes.component.html`

```html
<!-- input -->
<div [y]="{ a: 1 } // c" (z)="a() // c"></div>

<!-- ours -->
<div
  [y]="
    { a: 1 } // c
  "
  (z)="
    a() // c
  "
></div>

<!-- prettier -->
<div
  [y]="{ a: 1 }" // c
  (z)="
    a() // c
  "
></div>
```

A comment in a binding's value stays in the value, its quotes after it.
Prettier prints an object binding's comment past the closing quote, out of the value: Angular reads it as a start-tag comment there, so only its position changes.

## js-in-angular-angularjs-attributes-as-written

- Why: uniform-rule (same construct, same output: `ng-click`, and these attributes in a `.html` file, as Prettier prints them)
- Pin: `conformance/fixtures/js-in-angular/angularjs-attributes-as-written.component.html`
- Conformance:
  - `externals/prettier/angular/angular/angularjs.html`
  - `externals/prettier/angular/angular/ng-model-options.html`
  - `externals/prettier/angular/bracket-same-line/angularjs.html`

```html
<!-- input -->
<div ng-if="$ctrl .shouldShowWarning&&!$ctrl.loading" ng-click="a&&b" ng-model-options="{ debounce : 1000 }"></div>

<!-- ours -->
<div
  ng-if="$ctrl .shouldShowWarning&&!$ctrl.loading"
  ng-click="a&&b"
  ng-model-options="{ debounce : 1000 }"
></div>

<!-- prettier -->
<div
  ng-if="$ctrl.shouldShowWarning && !$ctrl.loading"
  ng-click="a&&b"
  ng-model-options="{ debounce: 1000 }"
></div>
```

AngularJS's attributes print as written, as any attribute Angular's compiler does not read: AngularJS is not supported, as Vue 2 is not (DIVERGENCES.md#js-in-vue-bitwise-or).
Prettier formats six of them (`ng-if`, `ng-show`, `ng-hide`, `ng-class`, `ng-style`, `ng-model-options`) as Angular bindings, under `parser: angular` only.

## js-in-angular-microsyntax-keys-as-written

- Why: uniform-rule (names print as written: Angular's keys, aliases, pipe names, as tag and attribute names)
- Pin: `conformance/fixtures/js-in-angular/microsyntax-keys-as-written.component.html`

```html
<!-- input -->
<div *ngIf="cond; els - e other"></div>
<li *ngFor="let a of b; 'trackBy': f"></li>

<!-- ours -->
<div *ngIf="cond; els - e: other"></div>
<li *ngFor="let a of b; 'trackBy': f"></li>

<!-- prettier -->
<div *ngIf="cond; &quot;els-e&quot;: other"></div>
<li *ngFor="let a of b; trackBy: f"></li>
```

A key in a structural directive's value (`*ngIf`, `*ngFor`) keeps its spelling, as Angular's other names do: a pipe's name, an alias, a tag and an attribute name (crates/oxc_formatter_htmlish/DIVERGENCES.md#tag-name-case).
What follows it prints as Prettier prints it (the `:`).
Prettier prints the name Angular reads from it, quoted where it is no identifier.

## js-in-angular-let-comment-as-written

- Why: semantics (Angular ends `@let` at its `;`, and reads what follows as text)
- Pin: `conformance/fixtures/js-in-angular/let-comment-as-written.component.html`

```html
<!-- input -->
@let bar = a // c
;

<!-- ours -->
@let bar = a // c
;

<!-- prettier -->
@let bar =
  a; // c
```

A `@let` whose value ends in a comment prints its value as written up to the `;`, the line break that ends the comment too; its name and `=` format.
Prettier prints the comment after the `;`, outside the declaration, where Angular reads `// c` as text, rendered in the page.

## js-in-angular-tailwind-bind-class

- Why: uniform-rule (same construct, same output: `[class]`)
- Pin: `conformance/fixtures/js-in-angular/sort-tailwindcss-attributes/bindings.component.html`

```html
<!-- input (sortTailwindcss: {}) -->
<div [class]="'p-4 flex'" bind-class="'p-4 flex'"></div>

<!-- ours -->
<div [class]="'flex p-4'" bind-class="'flex p-4'"></div>

<!-- prettier (prettier-plugin-tailwindcss) -->
<div [class]="'flex p-4'" bind-class="'p-4 flex'"></div>
```

`bind-class` is Angular's other spelling of `[class]` and sorts as it does, as `bind-x` does for a listed `[x]`.
prettier-plugin-tailwindcss reads the names in `[…]` only.

## tailwind-preserve-whitespace-class

- Why: uniform-rule (a user option governs everywhere)
- Pin: `conformance/fixtures/sort-tailwindcss/preserve-whitespace/class-attribute.html`

```html
<!-- input (sortTailwindcss: { preserveWhitespace: true }) -->
<div class="  p-4   flex
    m-2 "></div>

<!-- ours -->
<div
  class="  m-2   flex
    p-4 "
></div>

<!-- prettier (prettier-plugin-tailwindcss) -->
<div class="m-2 flex p-4"></div>
```

`sortTailwindcss.preserveWhitespace` keeps a sorted class list's whitespace in every language, a `class` in HTML, Vue, Angular and Astro markup too,
as it does in a JSX `className` and a JS string or template literal (`conformance/fixtures/sort-tailwindcss/preserve-whitespace/`).
A line break it keeps breaks the tag, as one in any attribute's value does.
Prettier's HTML printer collapses a `class` after the plugin sorts it, whatever the option.
Without the option a class list prints its names one space apart, as HTML's rule does (crates/oxc_formatter_htmlish/DIVERGENCES.md#astro-class-on-one-line).

## tailwind-interpolated-value-as-written

- Why: uniform-rule (same construct, same output: an Angular `class` holding a `{{ }}`)
- Pin: `conformance/fixtures/svelte/sort-tailwindcss-attributes/interpolated-value.svelte`, `conformance/fixtures/sort-tailwindcss/astro/template-literal-value.astro`

```svelte
<!-- input (sortTailwindcss: {}) -->
<b class="p-4 flex {a ? 'p-4 flex' : ''}">x</b>

<!-- ours -->
<b class="p-4 flex {a ? 'p-4 flex' : ''}">x</b>

<!-- prettier (prettier-plugin-tailwindcss) -->
<b class="flex p-4 {a ? 'flex p-4' : ''}">x</b>
```

`sortTailwindcss` sorts a value that is a class list (`class="…"`) or code (`class={…}`, Vue's `:class`, Angular's `[class]`).
One the markup interpolates keeps its classes as written, in its text and its code:
Svelte's `"a {b}"` (an element's `class="{b}"` too) and Angular's `"a {{ b }}"`, but for a `sortTailwindcss.functions` call in the code.
Astro's `` class=`a` `` prints as written whole, a `${}` in it or not.
A template literal in code sorts (`` class={`a ${b}`} ``).

## styled-extend-tag

- Why: cost
- Pin: `conformance/fixtures/css-in-js/styled-extend-tag.js`
- Conformance:
  - `externals/prettier/js/multiparser-css/styled-components.js`

```js
/* input */
const TomatoButton = Button.extend`
	color  : tomato  ;
`;

/* ours */
const TomatoButton = Button.extend`
	color  : tomato  ;
`;

/* prettier */
const TomatoButton = Button.extend`
  color: tomato;
`;
```

`Xxx.extend` / `Xxx.extend.attr(...)` (styled-components v3, removed in v4) is not recognized as a css-in-js tag,
so its template stays verbatim; Prettier still formats it. Deprecated API, not worth extending the tag heuristic.

## embedded-template-short-argument

- Why: invariant
- Pin: `conformance/fixtures/gql-in-js/embedded-template-short-argument.js`

```js
/* input */
const schema = graphql(`query{users{x}}`);

/* ours */
const schema = graphql(`
  query {
    users {
      x
    }
  }
`);

/* prettier */
const schema =
  graphql(`
    query {
      users {
        x
      }
    }
  `);
```

To decide whether an assignment breaks after `=`, Prettier checks if a sole template argument is short by its source text.
An embedded template is rewritten, so that text says nothing about the output:
the first pass breaks after `=`, and the second pass hugs, which is not a fixpoint.
We treat an embedded template as never short, which gives Prettier's second-pass output (its fixpoint).

## embedded-template-invalid-content

- Why: uniform-rule (same construct, same output: the same template with valid content)
- Pin: `conformance/fixtures/gql-in-js/embedded-template-invalid-content.js`

```js
/* input */
foo(
  gql`
    query {{{
  `
);

/* ours */
foo(gql`
    query {{{
  `);

/* prettier */
foo(
  gql`
    query {{{
  `,
);
```

The layout of an embedded template as a sole argument or an arrow body is decided from the AST, whether its content formats or not.
Prettier falls back to the source shape when the content fails to format, while it hugs the same template with valid content.
The verbatim content cannot be re-indented, so its source indentation stays and may look misaligned once hugged (as with any verbatim template Prettier hugs).
Under `embeddedLanguageFormatting: off`, the source shape still decides, like Prettier.

## embedded-markdown-text-newline-column

- Why: invariant
- Pin: `conformance/fixtures/md-in-js/ignored-block-in-list.js`, `conformance/fixtures/xxx-in-md/multiline-text-in-nested-root.md`, `conformance/fixtures/html/markdown-script-multiline-text.html`

```js
/* input */
const doc = markdown`
  - inner

    <!-- prettier-ignore -->
    | a | b |
    |--|--|
`;

/* ours */
const doc = markdown`
  - inner

    <!-- prettier-ignore -->
    | a | b |
    |--|--|
`;

/* prettier */
const doc = markdown`
  - inner

    <!-- prettier-ignore -->
    | a | b |
  |--|--|
`;
```

```html
<!-- input -->
<div>
  <script type="text/markdown">
    <!-- prettier-ignore-start -->
    | a | b |
    |--|--|
    <!-- prettier-ignore-end -->
  </script>
</div>

<!-- ours -->
<div>
  <script type="text/markdown">
    <!-- prettier-ignore-start -->
    | a | b |
    |--|--|
    <!-- prettier-ignore-end -->
  </script>
</div>

<!-- prettier -->
<div>
  <script type="text/markdown">
    <!-- prettier-ignore-start -->
| a | b |
|--|--|
<!-- prettier-ignore-end -->
  </script>
</div>
```

A newline inside a text of the embedded markdown (a `prettier-ignore`d block or range) resumes at the markdown's column 0, as in a Markdown code block:
in a `markdown` template, and in a `<script type="text/markdown">` body.
Prettier resumes it at the host's column 0 while the text keeps its own indentation, so every pass moves the line left by the markdown's indentation: it is not a fixpoint.
In a `<script>`, the next pass reads the body with no common indentation left, so its other lines are indented code blocks there.

## line-ranged-code-block

- Why: uniform-rule (same construct, same output: `` ```js{1,3} ``)
- Pin: `conformance/fixtures/xxx-in-md/line-ranged-code-block.md`

````markdown
<!-- input -->
```js {4}
const a = [
  1, 2,
];
console.log(a);
```

<!-- ours -->
```js {4}
const a = [
  1, 2,
];
console.log(a);
```

<!-- prettier -->
```js {4}
const a = [1, 2];
console.log(a);
```
````

A code block whose meta addresses lines by number (`{1,3-5}`, VitePress / Docusaurus line highlighting) stays as written:
formatting moves the lines the numbers point at.
Above, `{4}` highlights `console.log(a)`; Prettier's output has two lines, so it highlights nothing.
Prettier formats it when a space separates the language, and keeps `js{1,3}` as written because `js{1,3}` is no language it knows.

## lwc-code-block

- Why: uniform-rule (code fence names follow Shiki's vocabulary)
- Pin: `conformance/fixtures/xxx-in-md/lwc-code-block.md`
- Conformance:
  - `externals/prettier/markdown/code/lwc/lwc.md`

````markdown
<!-- input -->
```lwc
<x-a attr={b}>
    c</x-a>
```

<!-- ours -->
```lwc
<x-a attr={b}>
    c</x-a>
```

<!-- prettier -->
```lwc
<x-a attr={b}> c</x-a>
```
````

A Markdown code block's language is looked up in Shiki's ids and aliases (`route_embedded()` in `src/core/language.rs`);
`lwc` is none of them, so the block stays as written.
Prettier looks it up in linguist, where `lwc` is an alias of its Lightning Web Components language.

## whitespace-only-code-block

- Why: uniform-rule (embedded script formats like its standalone file)
- Pin: `conformance/fixtures/xxx-in-md/whitespace-only-code-block.md`

`````markdown
<!-- input -->
```json


```

<!-- ours -->
```json

```

<!-- prettier -->
```json


```
`````

A blank `.json` file formats to an empty one, and so does a code block of blank lines, an empty block like `jsonc` / `css` / `js` in Prettier too.
Prettier keeps `json` / `json5` blocks as written: their parser rejects a blank document inside Markdown.

## blank-line-in-text-in-container

- Why: uniform-rule (an empty line takes no indention; `oxc_formatter_core`'s FORMATTER_POLICY.md "Blank lines")
- Pin: `conformance/fixtures/xxx-in-md/blank-line-in-text-in-container.md`
- Conformance:
  - `externals/prettier/markdown/code/0-indent-js.md`

`````markdown
<!-- input -->
- item

  ```js
  const s = `a

  b`;
  ```

<!-- ours -->
- item

  ```js
  const s = `a

  b`;
  ```

<!-- prettier: the blank line is `  ` -->
- item

  ```js
  const s = `a
  
  b`;
  ```
`````

`````markdown
<!-- input -->
> ```js
> const s = `a
>
> b`;
> ```

<!-- ours -->
> ```js
> const s = `a
>
> b`;
> ```

<!-- prettier: the blank line is `> ` -->
> ```js
> const s = `a
> 
> b`;
> ```
`````

A blank line inside a multi-line text of a code block in a list item or a blockquote takes no indentation, and the blockquote's `>` no trailing space,
as Prettier prints a blank line of a code block whose language it does not format (` ```text `).
Prettier's `replaceEndOfLine()` turns the child's strings into literal lines, which write the container's indentation without trimming it.

## multiline-text-in-code-block-fits

- Why: uniform-rule (embedded code formats like its standalone file)
- Pin: `conformance/fixtures/xxx-in-md/multiline-comment-in-css-value.md`
- Conformance:
  - `externals/mdn-css-guides/scroll-driven_animations/timeline_insets/index.md`

`````markdown
<!-- input -->
```css
article {
  background-image: linear-gradient(
    to top,
    transparent 59.5px,
    red 74.5px 75.5px,
    transparent 75.5px /* 174.5px,
    green 174.5px 154.5px,
    transparent 175.5px*/
  );
}
```

<!-- ours -->
```css
article {
  background-image: linear-gradient(
    to top,
    transparent 59.5px,
    red 74.5px 75.5px,
    transparent 75.5px
      /* 174.5px,
    green 174.5px 154.5px,
    transparent 175.5px*/
  );
}
```

<!-- prettier -->
```css
article {
  background-image: linear-gradient(
    to top,
    transparent 59.5px,
    red 74.5px 75.5px,
    transparent 75.5px /* 174.5px,
    green 174.5px 154.5px,
    transparent 175.5px*/
  );
}
```
`````

A multi-line text in a code block measures as in its standalone file, which Prettier also prints as ours.
Prettier's `replaceEndOfLine()` turns the child's strings into literal lines, and a line fits where a multi-line string does not.

## astro-sequence-in-call-arguments-as-written

- Why: semantics (Astro's compiler puts an HTML element's attribute value and a spread's argument in a call's arguments)
- Pin: `conformance/fixtures/astro/sequence.astro`

```astro
<!-- input -->
<p>{a, b}</p>
<C x={a, b} />
<i x={a, b} {...a, b}></i>

<!-- ours -->
<p>{(a, b)}</p>
<C x={(a, b)} />
<i x={a, b} {...a, b}></i>

<!-- prettier -->
<p>{(a, b)}</p>
<C x={(a, b)} />
<i x={(a, b)} {...(a, b)}></i>
```

Astro's compiler writes an HTML element's attribute value and a spread's argument into a call's arguments as written
(`$$addAttribute(a, b, "x")`, `$$spreadAttributes(a, b)`), where `a, b` is two arguments; in parens it is one (`$$addAttribute((a, b), "x")`).
A child's and a prop's code is one value either way (`${a, b}`, `{ "x": (a, b) }`), so it prints in parens there, as Prettier's JSX printer prints it.
The editor's type check (`astro check`, the TSX `@astrojs/compiler` converts to) rejects a sequence with no parens in a child, a prop and an attribute value (TypeScript's 18007):
the parens clear it in a child and a prop; in an attribute value, where they would change the build, it stays as the source has it.

## astro-style-lang-sass

- Why: cost
- Pin: `conformance/fixtures/astro/style-lang-sass.astro`
- Conformance:
  - `externals/plugin-astro/styles/with-sass/input.astro`
  - `externals/plugin-astro/styles/with-indented-sass/input.astro`
  - `externals/plugin-astro/styles/format-nested-sass-style-tag-content/input.astro`

```astro
<!-- input -->
<style lang="sass">
.a
      color: red
</style>

<!-- ours -->
<style lang="sass">
.a
      color: red
</style>

<!-- prettier -->
<style lang="sass">
  .a
    color: red
</style>
```

`<style lang="sass">` (indented syntax) stays verbatim, consistent with Vue / Svelte and also `.sass` file.
`prettier-plugin-astro` formats it with bundled `sass-formatter`, which we do not bundle (patched out).
Rare in Astro projects (GitHub code search, 2026-10: about 350 files in 72 repos, vs 29k for `lang="scss"`).
Not tested but `oxc-css-parser` already parses it, so we can add Sass support for `oxc_formatter_css` in the future.

## astro-style-comment-as-written

- Why: uniform-rule (same construct, same output: a block comment in a `.css` file, and in a `<style>` body of a `.vue` or `.html` file)
- Pin: `conformance/fixtures/astro/style-comment-as-written.astro`

```astro
<!-- input, indented with tabs -->
<style>
	.a {
		/* one
		two */
		color: red;
	}
</style>

<!-- ours -->
<style>
  .a {
    /* one
		two */
    color: red;
  }
</style>

<!-- prettier -->
<style>
  .a {
    /* one
  	two */
    color: red;
  }
</style>
```

A block comment's lines after its first print as written, as Prettier prints them in a `.css` file and in a `<style>` body of a `.vue` or `.html` file.
`prettier-plugin-astro` takes the body's common indentation off before the CSS formats it (its `manualDedent`, by character count) and indents the output again,
which moves those lines by the difference: the tab-indented body above gets a line of two spaces and a tab.

## astro-jsx-style-between-inline-whitespace

- Why: semantics (the whitespace around a `<style>` Astro's compiler extracts renders between its siblings)
- Pin: `conformance/fixtures/astro/jsx/style-between-inline.astro`

```astro
<!-- input -->
<span>a</span> <style>p{color:red}</style> <span>b</span>

<!-- ours -->
<span>a</span>{" "}
<style>
  p {
    color: red;
  }
</style>{" "}
<span>b</span>

<!-- prettier -->
<span>a</span>
<style>
  p {
    color: red;
  }
</style>
<span>b</span>
```

Astro's compiler extracts a `<style>` and joins the whitespace around it (`<span>a</span>  <span>b</span>`), so a `<style>` is transparent to the whitespace rules:
under `astro.compressHTML: "jsx"`, where a line break's whitespace renders nothing, a same-line space around it stays, written `{" "}` where the line breaks.
`prettier-plugin-astro` lays a `<style>` out as a block, dropping that whitespace (`<span>a</span><span>b</span>`).

Whitespace with only what the compiler leaves out up to its parent's edge renders nothing (`DialectRules::left_out`):
an extracted `<style>`, and a hoisted `<script>` and a comment but under `"none"`.
`<b><i>x</i> <style>…</style></b>` renders `<b><i>x</i></b>`, so no space goes before `</b>`, as in `prettier-plugin-astro`'s output.

## astro-jsx-whitespace-sensitivity-ignore

- Why: semantics (Astro's compiler keeps a same-line space under `astro.compressHTML: "jsx"`; withastro/prettier-plugin-astro#500)
- Pin: `conformance/fixtures/astro/jsx/whitespace-sensitivity-ignore/expression-spaces.astro`

```astro
<!-- input, `htmlWhitespaceSensitivity: "ignore"` -->
<p>Get {credits} credits</p>
<p>Hi {name}, welcome</p>

<!-- ours -->
<p>Get {credits} credits</p>
<p>Hi {name}, welcome</p>

<!-- prettier -->
<p>Get{credits}credits</p>
<p>Hi{name}, welcome</p>
```

Under `"jsx"` a same-line space next to an expression is content its compiler keeps, which `"ignore"` does not drop there.
`prettier-plugin-astro` drops one around an expression under `"ignore"`, which renders "Get2500credits".
Next to an element `"ignore"` still applies under `"jsx"`, as in `prettier-plugin-astro` (`<p>a <i>x</i> b</p>` prints `a<i>x</i>b`).

## astro-jsx-multiple-roots

- Why: semantics
- Pin: `conformance/fixtures/astro/jsx/multiple-roots.astro`, `conformance/fixtures/astro/compress-html/multiple-roots.astro`
- Conformance:
  - `externals/plugin-astro/other/expression-multiple-roots-stress/input.astro`
  - `externals/plugin-astro/other/expression-multiple-roots/input.astro`

```astro
<!-- input -->
{list.map((x) => <li>{x}</li><li>{x}</li>)}

<!-- ours -->
{list.map((x) => (
  <li>{x}</li>
  <li>{x}</li>
))}

<!-- prettier -->
{list.map((x) => (
  <>
    <li>{x}</li>
    <li>{x}</li>
  </>
))}
```

`prettier-plugin-astro` wraps the roots of markup in a `{}` in `<>`, as Prettier's JSX printer needs one root (in `astro.compressHTML: "html"` too), a comment's alone too (`{<!-- c -->}` prints `{<><!-- c --></>}`),
but Astro's compiler reads `<>` as its `Fragment` component, which the roots then render through, in every mode:
under `"html"` its slot keeps the whitespace at its edges, so each item renders with a space before and after it (`<b>${x}</b> <i>${x}</i>` becomes ` <b>${x}</b> <i>${x}</i> `).
JS lays them out as the children of an element printing no tags (`JsxMarkup::children`), the template's own as well.

## astro-jsx-component-text-edges

- Why: semantics (withastro/compiler-rs#216, withastro/compiler-rs#222)
- Pin: `conformance/fixtures/astro/jsx/component-text-edges.astro`
- Conformance:
  - `externals/plugin-astro/options/option-html-whitespace-sensitivity-ignore-component/input.astro`
  - `externals/plugin-astro/other/dotted-component-name/input.astro`

```astro
<!-- input -->
<Button>
  Code
</Button>
<Comp> a <b>x</b></Comp>
<AnchorHeading level="2" id="a">A heading</AnchorHeading>

<!-- ours -->
<Button>
  Code
</Button>
<Comp> a <b>x</b></Comp>
<AnchorHeading level="2" id="a">A heading</AnchorHeading>

<!-- prettier -->
<Button>Code</Button>
<Comp>
  {" "}
  a <b>x</b>
</Comp>
<AnchorHeading level="2" id="a">
  A heading
</AnchorHeading>
```

In `astro.compressHTML: "jsx"`, Astro's compiler passes a component's direct text to its slot as written, whitespace with a line break included,
where JSX drops it: `<Button>` gets `⏎  Code⏎`, not `Code`, and a component reading its slot as a string sees the difference.
Prettier's JSX printer breaks the children of an element of two attributes or more onto lines of their own, which gives `<AnchorHeading>` edges it had none of (`⏎  A heading⏎`).
JS keeps a text's edges as written by the element's name (`JsxMarkup::reads_raw_text`): none stays none, a line break stays one, a space stays one where the children fit on one line.
It keeps whether an edge has whitespace, not always its kind: a space may print as a line break where the children break, as between its words.
That is the rule for a text in every dialect and mode: whether whitespace is there renders, its kind does not under CSS's default `white-space`,
so a text wraps between its words but in an element known by its name to keep it (`pre`, `textarea`).
Astro's compiler passes a text as written in an element too under `"html"` and `"none"`, and so does HTML (Angular under `preserveWhitespaces`);
Vue, Angular by default and JSX collapse it. A slot a component puts in a `<pre>`, as an element styled `white-space: pre`, is one no formatter sees.
`prettier-plugin-astro`'s draft withastro/prettier-plugin-astro#499 (for withastro/prettier-plugin-astro#498) keeps a component's text as written where its children are text only,
the one place of these it would keep the kind in.

## astro-expression-shorthand-as-written

- Why: semantics (Astro's compiler makes the shorthand's source its attribute's name)
- Pin: `conformance/fixtures/astro/shorthand-expression.astro`

```astro
<!-- input -->
<div {{a:1}}></div>
<Comp {{ a:1 }} />

<!-- ours -->
<div {{a:1}}></div>
<Comp {{ a:1 }} />

<!-- prettier -->
<div {{ a: 1 }}></div>
<Comp {{ a: 1 }} />
```

A shorthand whose code is no identifier reads as an attribute named by its source, trimmed (`$$addAttribute({ a: 1 }, "{a:1}")`), which Astro's compilers accept:
formatting the code renames the attribute, so it prints as written, as a shorthand of an identifier does (but `astro.allowShorthand`).
On an HTML element, Astro's runtime renders no attribute whose name holds whitespace, so the formatted `<div>` loses its `{a:1}` attribute;
a component gets the prop under the other key (`"{ a: 1 }"`).
`prettier-plugin-astro` formats the code.
The editor's TSX (`convertToTSX`) reads no such shorthand (`<div {...{"{a:1}}} ></div>`, a syntax error).

## astro-script-unknown-type-as-written

- Why: semantics (Astro's compiler writes the body of a `<script>` of an unknown `type` into the page as written, a data block a script reads)
- Pin: `conformance/fixtures/astro/script-unknown-type.astro`

```astro
<!-- input -->
<script type="text/x-template">a  =  1</script>

<!-- ours -->
<script type="text/x-template">a  =  1</script>

<!-- prettier -->
<script type="text/x-template">
  a = 1;
</script>
```

A `<script>` of a `type` no language names is raw text to Astro's compiler and to the browser, which runs nothing of it: its text is the value a script reads (`textContent`),
so it is no code to format, and its body prints as written as any that does not format (crates/oxc_formatter_htmlish/DIVERGENCES.md#verbatim-embedded-body).
`prettier-plugin-astro` formats it as JS.

## astro-rejected-frontmatter-as-written

- Why: uniform-rule (a part whose boundary is the host's prints as written where its compiler rejects it, in every dialect and mode: crates/oxc_formatter_core/FORMATTER_POLICY.md "Error semantics")
- Pin: `conformance/fixtures/astro/rejected-frontmatter.astro`

```astro
<!-- input -->
---
const a =
---
<p>{  x  }</p>

<!-- ours -->
---
const a =
---

<p>{x}</p>

<!-- prettier: the file fails, `SyntaxError: Unexpected token` -->
```

A frontmatter JS cannot parse prints as written and the rest formats: its fences bound it, as Astro's compiler reads them,
so it bounds its failure, as a Vue `{{ a + }}` or an Angular `(click)="// c"` prints as written in Prettier's output and ours, and a Markdown fence's code.
A `{}`'s code JS cannot parse fails the file, as in Prettier's output: its `}` is where JS's grammar ends the code, which no reader can tell where JS rejects it (crates/oxc_formatter_htmlish/AGENTS.md "Embedded languages").
Astro's compiler reports the code, and `astro build` fails; `prettier-plugin-astro` fails the whole file.

## astro-jsx-mode-decides-layout-only

- Why: uniform-rule (`astro.compressHTML` decides how whitespace reads and the markup's layout only: an option and a comment's directive as in `"html"` and `"none"`)
- Pin: `conformance/fixtures/astro/jsx/allow-shorthand/shorthand.astro`, `conformance/fixtures/astro/jsx/prettier-ignore.astro`

```astro
<!-- input, `astro.allowShorthand: true` -->
<div a={a} c={d} />
<!-- prettier-ignore-attribute class -->
<div class="a   b"   id="x" />

<!-- ours -->
<div {a} c={d} />
<!-- prettier-ignore-attribute class -->
<div class="a   b" id="x" />

<!-- prettier -->
<div a={a} c={d} />
<!-- prettier-ignore-attribute class -->
<div class="a b" id="x" />
```

The file is Astro's in every mode (crates/oxc_formatter_htmlish/AGENTS.md "What Astro reads"): under `"jsx"`, as under `"html"` and `"none"`,
`astro.allowShorthand` decides a shorthand both ways and `<!-- prettier-ignore-attribute -->` keeps the attributes it names as written,
as `<!-- prettier-ignore -->` keeps a node in every mode in both outputs. What JSX cannot express of them is a hole the host writes (`print/astro/jsx.rs`).
`prettier-plugin-astro` lays out `"jsx"` by Prettier's JSX printer, which reads neither: it keeps `a={a}` and `{a}` as written there, and formats an ignored attribute.

## astro-html-mode-jsx-single-quote

- Why: uniform-rule (markup lays out in its mode's language: HTML's attribute quotes under `astro.compressHTML: "html"` / `"none"`, which Prettier picks with no regard to `jsxSingleQuote` in a `.html` or `.vue` file)
- Pin: `conformance/fixtures/astro/compress-html/jsx-single-quote/attribute-quotes.astro`, `conformance/fixtures/astro/compress-html/jsx-single-quote/htmlish-written.astro`, `conformance/fixtures/astro/jsx/jsx-single-quote/htmlish-written.astro`

```astro
<!-- input, `astro.compressHTML: "html"`, `jsxSingleQuote: true` -->
<div a="x">t</div>
<Card b="y" />

<!-- ours -->
<div a="x">t</div>
<Card b="y" />

<!-- prettier -->
<div a='x'>t</div>
<Card b='y' />
```

Under `"html"` and `"none"` an attribute's quote is HTML's rule's, `"` unless the value holds more of it, a component's prop's too (crates/oxc_formatter_htmlish/DIVERGENCES.md#astro-component-prop-as-written);
`jsxSingleQuote` applies under `"jsx"`, where the template lays out as JSX (`oxc_formatter_htmlish`'s AGENTS.md "What Astro reads" rule 3),
to the attributes htmlish writes there too (a `<pre>`'s, a `<textarea>`'s, an `is:raw` element's, a `style` value), by one rule:
`'` unless the value as printed holds more `'` than `"`, the chosen quote escaped, and the strings of an `on*` value in `"` (`onclick='f("a")'`).
`prettier-plugin-astro` follows `jsxSingleQuote` in every mode.

## astro-expression-markup-in-parens

- Why: uniform-rule (a `{}`'s code lays out as JS wherever it is, in every mode)
- Pin: `conformance/fixtures/astro/compress-html/markup-parens.astro`, `conformance/fixtures/astro/jsx/script-in-expression.astro`
- Conformance:
  - `externals/astro-examples/blog/src/pages/blog/index.astro`
  - `externals/astro-examples/hackernews/src/components/Nav.astro`
  - `externals/astro-examples/portfolio/src/components/Icon.astro`
  - `externals/astro-examples/portfolio/src/components/Nav.astro`
  - `externals/astro-examples/portfolio/src/pages/index.astro`
  - `externals/astro-examples/portfolio/src/pages/work.astro`
  - `externals/astro-examples/portfolio/src/pages/work/*`
  - `externals/astro-examples/ssr/src/components/ProductListing.astro`
  - `externals/astro-examples/ssr/src/components/TextDecorationSkip.astro`
  - `externals/astro-examples/ssr/src/pages/cart.astro`
  - `externals/astro-examples/starlog/src/pages/index.astro`
  - `externals/astro-starlight/src/components-internals/TableOfContents/TableOfContentsList.astro`
  - `externals/astro-starlight/src/components/EditLink.astro`
  - `externals/astro-starlight/src/components/Footer.astro`
  - `externals/astro-starlight/src/components/Hero.astro`
  - `externals/astro-starlight/src/components/LanguageSelect.astro`
  - `externals/astro-starlight/src/components/LastUpdated.astro`
  - `externals/astro-starlight/src/components/MobileTableOfContents.astro`
  - `externals/astro-starlight/src/components/PageFrame.astro`
  - `externals/astro-starlight/src/components/Pagination.astro`
  - `externals/astro-starlight/src/components/SidebarSublist.astro`
  - `externals/astro-starlight/src/components/SocialIcons.astro`
  - `externals/astro-starlight/src/components/TableOfContents.astro`
  - `externals/astro-starlight/src/components/TwoColumnContent.astro`
  - `externals/astro-starlight/src/user-components/Tabs.astro`
  - `externals/astrowind/components/blog/List.astro`
  - `externals/astrowind/components/blog/Pagination.astro`
  - `externals/astrowind/components/blog/Tags.astro`
  - `externals/astrowind/components/common/ToggleTheme.astro`
  - `externals/astrowind/components/ui/Form.astro`
  - `externals/astrowind/components/ui/Headline.astro`
  - `externals/astrowind/components/ui/Timeline.astro`
  - `externals/astrowind/components/widgets/BlogHighlightedPosts.astro`
  - `externals/astrowind/components/widgets/BlogLatestPosts.astro`
  - `externals/astrowind/components/widgets/Brands.astro`
  - `externals/astrowind/components/widgets/CallToAction.astro`
  - `externals/astrowind/components/widgets/Contact.astro`
  - `externals/astrowind/components/widgets/Content.astro`
  - `externals/astrowind/components/widgets/FAQs.astro`
  - `externals/astrowind/components/widgets/Features.astro`
  - `externals/astrowind/components/widgets/Features2.astro`
  - `externals/astrowind/components/widgets/Features3.astro`
  - `externals/astrowind/components/widgets/Footer.astro`
  - `externals/astrowind/components/widgets/Header.astro`
  - `externals/astrowind/components/widgets/Hero.astro`
  - `externals/astrowind/components/widgets/Hero2.astro`
  - `externals/astrowind/components/widgets/HeroText.astro`
  - `externals/astrowind/components/widgets/Pricing.astro`
  - `externals/astrowind/components/widgets/Stats.astro`
  - `externals/astrowind/components/widgets/Steps.astro`
  - `externals/astrowind/components/widgets/Steps2.astro`
  - `externals/astrowind/components/widgets/Testimonials.astro`
  - `externals/fulldev-ui/components/blocks/articles-1.astro`
  - `externals/fulldev-ui/components/blocks/articles-2.astro`
  - `externals/fulldev-ui/components/blocks/articles-3.astro`
  - `externals/fulldev-ui/components/blocks/articles-4.astro`
  - `externals/fulldev-ui/components/blocks/banner-2.astro`
  - `externals/fulldev-ui/components/blocks/blocks-1.astro`
  - `externals/fulldev-ui/components/blocks/contact-1.astro`
  - `externals/fulldev-ui/components/blocks/contact-2.astro`
  - `externals/fulldev-ui/components/blocks/contact-3.astro`
  - `externals/fulldev-ui/components/blocks/content-1.astro`
  - `externals/fulldev-ui/components/blocks/content-2.astro`
  - `externals/fulldev-ui/components/blocks/content-3.astro`
  - `externals/fulldev-ui/components/blocks/content-4.astro`
  - `externals/fulldev-ui/components/blocks/cta-1.astro`
  - `externals/fulldev-ui/components/blocks/cta-2.astro`
  - `externals/fulldev-ui/components/blocks/cta-3.astro`
  - `externals/fulldev-ui/components/blocks/cta-4.astro`
  - `externals/fulldev-ui/components/blocks/cta-5.astro`
  - `externals/fulldev-ui/components/blocks/cta-6.astro`
  - `externals/fulldev-ui/components/blocks/cta-7.astro`
  - `externals/fulldev-ui/components/blocks/cta-8.astro`
  - `externals/fulldev-ui/components/blocks/doc-1.astro`
  - `externals/fulldev-ui/components/blocks/faqs-1.astro`
  - `externals/fulldev-ui/components/blocks/faqs-2.astro`
  - `externals/fulldev-ui/components/blocks/faqs-3.astro`
  - `externals/fulldev-ui/components/blocks/faqs-4.astro`
  - `externals/fulldev-ui/components/blocks/features-1.astro`
  - `externals/fulldev-ui/components/blocks/features-2.astro`
  - `externals/fulldev-ui/components/blocks/features-3.astro`
  - `externals/fulldev-ui/components/blocks/features-4.astro`
  - `externals/fulldev-ui/components/blocks/features-5.astro`
  - `externals/fulldev-ui/components/blocks/features-6.astro`
  - `externals/fulldev-ui/components/blocks/footer-1.astro`
  - `externals/fulldev-ui/components/blocks/footer-2.astro`
  - `externals/fulldev-ui/components/blocks/footer-3.astro`
  - `externals/fulldev-ui/components/blocks/header-1.astro`
  - `externals/fulldev-ui/components/blocks/header-2.astro`
  - `externals/fulldev-ui/components/blocks/header-3.astro`
  - `externals/fulldev-ui/components/blocks/header-4.astro`
  - `externals/fulldev-ui/components/blocks/header-5.astro`
  - `externals/fulldev-ui/components/blocks/hero-1.astro`
  - `externals/fulldev-ui/components/blocks/hero-10.astro`
  - `externals/fulldev-ui/components/blocks/hero-11.astro`
  - `externals/fulldev-ui/components/blocks/hero-12.astro`
  - `externals/fulldev-ui/components/blocks/hero-13.astro`
  - `externals/fulldev-ui/components/blocks/hero-2.astro`
  - `externals/fulldev-ui/components/blocks/hero-3.astro`
  - `externals/fulldev-ui/components/blocks/hero-4.astro`
  - `externals/fulldev-ui/components/blocks/hero-5.astro`
  - `externals/fulldev-ui/components/blocks/hero-6.astro`
  - `externals/fulldev-ui/components/blocks/hero-7.astro`
  - `externals/fulldev-ui/components/blocks/hero-8.astro`
  - `externals/fulldev-ui/components/blocks/hero-9.astro`
  - `externals/fulldev-ui/components/blocks/links-2.astro`
  - `externals/fulldev-ui/components/blocks/logos-1.astro`
  - `externals/fulldev-ui/components/blocks/logos-2.astro`
  - `externals/fulldev-ui/components/blocks/logos-3.astro`
  - `externals/fulldev-ui/components/blocks/pricing-1.astro`
  - `externals/fulldev-ui/components/blocks/pricing-2.astro`
  - `externals/fulldev-ui/components/blocks/pricing-3.astro`
  - `externals/fulldev-ui/components/blocks/product-1.astro`
  - `externals/fulldev-ui/components/blocks/products-1.astro`
  - `externals/fulldev-ui/components/blocks/products-2.astro`
  - `externals/fulldev-ui/components/blocks/products-3.astro`
  - `externals/fulldev-ui/components/blocks/products-4.astro`
  - `externals/fulldev-ui/components/blocks/products-5.astro`
  - `externals/fulldev-ui/components/blocks/reviews-1.astro`
  - `externals/fulldev-ui/components/blocks/reviews-2.astro`
  - `externals/fulldev-ui/components/blocks/reviews-3.astro`
  - `externals/fulldev-ui/components/blocks/reviews-4.astro`
  - `externals/fulldev-ui/components/blocks/reviews-5.astro`
  - `externals/fulldev-ui/components/blocks/services-1.astro`
  - `externals/fulldev-ui/components/blocks/services-2.astro`
  - `externals/fulldev-ui/components/blocks/services-3.astro`
  - `externals/fulldev-ui/components/blocks/services-4.astro`
  - `externals/fulldev-ui/components/blocks/services-5.astro`
  - `externals/fulldev-ui/components/blocks/services-6.astro`
  - `externals/fulldev-ui/components/blocks/services-7.astro`
  - `externals/fulldev-ui/components/blocks/sidebar-1.astro`
  - `externals/fulldev-ui/components/create.astro`
  - `externals/fulldev-ui/components/live-code.astro`
  - `externals/fulldev-ui/components/style-select.astro`
  - `externals/fulldev-ui/components/ui/banner/banner-container.astro`
  - `externals/fulldev-ui/components/ui/combobox/combobox-input.astro`
  - `externals/fulldev-ui/components/ui/combobox/combobox-item.astro`
  - `externals/fulldev-ui/components/ui/dialog/dialog-content.astro`
  - `externals/fulldev-ui/components/ui/field/field-error.astro`
  - `externals/fulldev-ui/components/ui/field/field-separator.astro`
  - `externals/fulldev-ui/components/ui/price/price-value.astro`
  - `externals/fulldev-ui/components/ui/rating/rating.astro`
  - `externals/fulldev-ui/components/ui/sheet/sheet-content.astro`
  - `externals/fulldev-ui/layouts/overview.astro`
  - `externals/plugin-astro/options/option-jsx-single-quote-false/input.astro`
  - `externals/plugin-astro/options/option-jsx-single-quote-true/input.astro`
  - `externals/plugin-astro/other/doctype-with-embedded-expr/input.astro`
  - `externals/plugin-astro/other/doctype-with-extra-attributes/input.astro`
  - `externals/plugin-astro/other/embedded-expr/input.astro`
  - `externals/plugin-astro/other/expression-with-inline-comments/input.astro`
  - `externals/plugin-astro/other/typescript-expression/input.astro`

```astro
<!-- input, `astro.compressHTML: "html"` -->
{list.map((item) => <li>{item}</li>)}
{editUrl && <a href={editUrl} class="sl-flex print:hidden"><Icon name="pencil" />{label}</a>}

<!-- ours -->
{list.map((item) => (
  <li>{item}</li>
))}
{editUrl && (
  <a href={editUrl} class="sl-flex print:hidden"
    ><Icon name="pencil" />{label}</a
  >
)}

<!-- prettier -->
{list.map((item) => <li>{item}</li>)}
{editUrl && <a href={editUrl} class="sl-flex print:hidden"
  ><Icon name="pencil" />{label}</a
>}
```

```astro
<!-- input, `astro.compressHTML: "jsx"` -->
{c && <script is:inline>foo()</script>}

<!-- ours -->
{c && (
  <script is:inline>
    foo();
  </script>
)}

<!-- prettier -->
{c && <script is:inline>
  foo();
</script>}
```

Markup in a `{}`'s code lays out as JSX's in every mode, every element alike, as the rest of the code does (DIVERGENCES.md#astro-expression-code-as-js):
in parens when it breaks (`&& (⏎  <a>…</a>⏎)`, `return (⏎  <div>…</div>⏎)`),
and in parens on lines of its own where it fits too as an arrow's body in a call that is the `{}`'s code (`{list.map((x) => (⏎  <li>{x}</li>⏎))}`, as JSX's in a container).
The parens are code, which Astro's compiler reads alike in every mode and renders nothing of, so where they go does not change with `astro.compressHTML`.
The mode decides only what is inside the markup (`oxc_formatter_htmlish`'s AGENTS.md "What Astro reads" rule 3):
under `"html"` / `"none"`, markup glued at an edge that does not fit on a line of its own still breaks inside a tag (`<a⏎  href…>`), where a line break renders nothing.
`prettier-plugin-astro` picks a printer by node instead: under `"html"` / `"none"`, an element with children by Prettier's HTML printer, in no parens,
and only an element of no children or a fragment `<>` by its JSX printer, which puts it in parens as ours puts every element;
under `"jsx"`, a `<script>` or `<style>` by its embedding path, in no parens.
Migrating from it under `"html"` / `"none"`, an element with children gains parens once: in every `{list.map((x) => <el>…</el>)}`, and in a `{cond && <el>…</el>}` that breaks.

## astro-jsx-attribute-values-formatted

- Why: uniform-rule (an attribute value formats by the language it holds, in every mode and dialect)
- Pin: `conformance/fixtures/astro/jsx/attribute-values.astro`, `conformance/fixtures/astro/compress-html/attribute-values.astro`
- Conformance:
  - `externals/fulldev-ui/components/ui/sheet/sheet-content.astro`
  - `externals/plugin-astro/basic/html-class-attribute-with-line-breaks/input.astro`
  - `externals/plugin-astro/basic/html-srcset-attribute/input.astro`
  - `externals/plugin-astro/basic/html-style-attribute/input.astro`
  - `externals/plugin-astro/options/option-astro-compress-html-html/input.astro`
  - `externals/plugin-astro/options/option-astro-compress-html-none/input.astro`
  - `externals/plugin-astro/other/srcset-commas/input.astro`
  - `externals/plugin-astro/other/style-attribute-quotes/input.astro`

```astro
<!-- input -->
<div style="color:red" onclick="f( )" class="  a   b
		c  ">x</div>

<!-- ours -->
<div style="color: red" onclick="f()" class="a b c">
  x
</div>

<!-- prettier -->
<div
  style="color:red"
  onclick="f( )"
  class="a b
		c"
>
  x
</div>
```

The mode decides how markup lays out (`oxc_formatter_htmlish`'s AGENTS.md "What Astro reads" rule 3), not what a value holds: Astro's compiler writes an HTML element's attribute as HTML in every mode.
So an HTML element's attribute values format in every mode, as in every dialect and as Prettier formats a `.html` file's (crates/oxc_formatter_htmlish/DIVERGENCES.md#astro-class-on-one-line):
`style` as CSS, `on*` as JS, `srcset` and `allow` by their rules; in `astro.compressHTML: "jsx"` each an attribute hole JS writes the HTML printer's output at.
`prettier-plugin-astro` prints them as written in `jsx` (JSX strings), and in `html` / `none` formats `style` and `srcset` but not `on*` and `allow`.
A string in a `style` value prints in `"`, as `&quot;` in the attribute (`style="font-family: &quot;Foo Bar&quot;"`), as Prettier prints a `.html` file's.
A prop prints as written in every mode (`<Card style="color:red" />`, crates/oxc_formatter_htmlish/DIVERGENCES.md#astro-component-prop-as-written).

## astro-expression-code-as-js

- Why: uniform-rule (a `{}`'s code lays out as JS wherever it is, in every mode)
- Pin: `conformance/fixtures/astro/jsx/pre-expression.astro`
- Conformance:
  - `externals/astro-examples/framework-alpine/src/components/Counter.astro`

```astro
<!-- input -->
<pre x-text="count">{ initialCount }</pre>

<!-- ours -->
<pre x-text="count">{initialCount}</pre>

<!-- prettier -->
<pre x-text="count">{ initialCount }</pre>
```

A `{}`'s code is JS, which JS lays out in every mode (`oxc_formatter_htmlish`'s AGENTS.md "What Astro reads"),
in `pre`-like content (`pre`, `textarea`) too, whose text, not code, it keeps (Astro's compiler outputs `${initialCount}` either way):
by JSX's container rule, its braces hugging the code, but in a hug (DIVERGENCES.md#astro-hug-breaks-at-braces), as a Svelte `{}`'s code does (DIVERGENCES.md#svelte-expression-code-as-js).
`prettier-plugin-astro` prints the code in `pre`-like content as written.

## astro-jsx-space-expression

- Why: invariant
- Pin: `conformance/fixtures/astro/jsx/space-expression.astro`

```astro
<!-- input -->
<div>{" "}</div>
<p>a{" "}b</p>
<span>{" "}</span>
<Comp>{" "}</Comp>

<!-- ours -->
<div></div>
<p>a b</p>
<span> </span>
<Comp>
  {" "}
</Comp>

<!-- prettier -->
<div> </div>
<p>a b</p>
<span> </span>
<Comp> </Comp>
```

Under `astro.compressHTML: "jsx"`, `{" "}` is JSX's spelling of a space, which an HTML element renders as it renders a space (`<p>a{" "}b</p>` prints `<p>a b</p>`):
it prints as that space, which a block's edge drops as any (crates/oxc_formatter_htmlish/DIVERGENCES.md#astro-empty-slot-whitespace).
Prettier's output is not a fixpoint: `<div> </div>` prints `<div></div>` on the next pass, and `<Comp> </Comp>` `<Comp />`.
A component's slot keeps it as written, where the compiler passes `{" "}` (`{ default: () => " " }`) and drops a whitespace text (no slot), which the plugin's first pass already loses.
Only a one-space string is JSX's whitespace: `{"  "}` and `` {` `} `` stay as written.

## astro-hug-breaks-at-braces

- Why: uniform-rule (a hug breaks at its delimiters)
- Pin: `conformance/fixtures/astro/compress-html/hugged-expression.astro`, `conformance/fixtures/astro/compress-html/markup-parens.astro`, `conformance/fixtures/astro/jsx/pre-expression.astro`
- Conformance:
  - `externals/plugin-astro/other/expression-in-inline-tag/input.astro`

```astro
<!-- input, `astro.compressHTML: "html"` -->
<span class="class">{someVeryLongIdentifierName + anotherVeryLongIdentifierName + third}</span>

<!-- ours -->
<span class="class">{
  someVeryLongIdentifierName + anotherVeryLongIdentifierName + third
}</span>

<!-- prettier -->
<span class="class"
  >{someVeryLongIdentifierName + anotherVeryLongIdentifierName + third}</span
>
```

A hug, an element whose only child is a `{}` of code or of leading markup glued to both its tags (`oxc_formatter_htmlish`'s AGENTS.md "Interpolations"), breaks at its delimiters before its code breaks,
the code on lines of its own, as every dialect's hug does (Vue's and Angular's as Prettier prints them, `<span>{{⏎  code⏎}}</span>`, and Svelte's), in `pre` and `textarea` too, under `"jsx"` as well.
So a hug's code lays out as in any dialect's hug, not as in a JSX container: a binary chain's continuation is not indented, a template literal's first line moves with it (`{⏎  `a⏎b`⏎}`).
A text a hug's markup ends in runs to the `}`, which Astro reads as that text's: no line break goes before that `}` (`{⏎  <a …>link</a⏎  >text}`).
A JSX container's rule there would break the code first, its shape by its kind (`{a +⏎  b}`, `{t(⏎  "x",⏎)}`, `{⏎  a.b⏎}`);
a `{}` glued to a sibling (`x{code}`) is no hug and keeps it (DIVERGENCES.md#astro-expression-code-as-js).
`prettier-plugin-astro` under `"html"` / `"none"` places a `{}` in an inline element as an inline word, borrowing the tag's `>`
(as `prettier-plugin-svelte` does under `htmlWhitespaceSensitivity: "strict"`); under `"jsx"` it lays such code out by JSX's container rule.

## front-matter-indented-delimiter

- Why: semantics
- Pin: `conformance/fixtures/xxx-in-md/front-matter-indented-delimiter.md`

```markdown
<!-- input -->
---
 ---
title:   Home
---

<!-- ours -->
---
 ---
title:   Home
---

<!-- prettier -->
---
---
title: Home
---
```

A front matter block whose body starts with an indented delimiter (` ---`, ` ...`, ` +++`) stays verbatim in CSS and Markdown (`write_front_matter` in `oxc_formatter_core`).
The indented delimiter does not close the block, but the body is trimmed before formatting, so it prints at the start of a line.
On the next parse (Prettier's and ours), the block closes there and the rest of the body moves into the document.

## script-end-in-embedded-template

- Why: semantics (the first `</script` ends an HTML `<script>`, the rest of the code becomes markup)
- Pin: `conformance/fixtures/html/script-end-in-gql-template.html`

```html
<!-- input -->
<script>
  const query = gql`
    query {
      field # <\/script>
    }
  `;
</script>

<!-- ours -->
<script>
  const query = gql`
    query {
      field # <\/script>
    }
  `;
</script>

<!-- prettier -->
<script>
  const query = gql`
    query {
      field # </script>
    }
  `;
</script>
```

An HTML `<script>` body never prints `</script`: one the formatting produces (an embedded template part printed from its cooked value, html-in-js or gql-in-js) prints as `<\/script`.
Prettier keeps it in html-in-js, css-in-js and markdown-in-js, but a gql-in-js part prints the cooked `</script`, which closes the `<script>` there.

## escaped-dollar-before-attribute-interpolation

- Why: semantics
- Pin: `conformance/fixtures/angular-in-js/escaped-dollar-before-attribute-interpolation.ts`

```ts
// input
@Component({ template: `<span title="\${{ price }}">x</span>` })
class Attribute {}

// ours
@Component({ template: `<span title="\${{ price }}">x</span>` })
class Attribute {}

// prettier
@Component({ template: `<span title="${{ price }}">x</span>` })
class Attribute {}
```

A `$` right before an attribute's `{{ }}` keeps its `\`: the child prints the `$` and the `{{` as two texts, and the template's escape reads the next text, so the two still make a `${` to escape.
Prettier drops the `\` there: the template then holds a `${{ price }}` expression, an object where the text was (a syntax error for a member access, `${{ item.price }}`).

## host-part-in-child-root

- Why: semantics
- Pin: `conformance/fixtures/html-in-js/host-part-in-child-root.js`, `conformance/fixtures/xxx-in-md/host-part-in-code-block.md`

````js
// input
const t = html`<div>
  <script type="text/markdown">
\`\`\`js
foo(${`first
last`});
\`\`\`
  </script>
</div>`;

// ours
const t = html`<div>
  <script type="text/markdown">
    \`\`\`js
    foo(
      ${`first
last`},
    );
    \`\`\`
  </script>
</div>`;

// prettier
const t = html`<div>
  <script type="text/markdown">
    \`\`\`js
    foo(
      ${`first
    last`},
    );
    \`\`\`
  </script>
</div>`;
````

A `${}` keeps its own columns inside a root of the child (here the Markdown code block's), so its template literal's value stays `first⏎last`.
Prettier substitutes the expression's doc into the child's, where its literal lines return to the child's root: the value gains the code block's indentation.

## host-part-in-blockquote

- Why: semantics
- Pin: `conformance/fixtures/html-in-js/host-part-in-blockquote.js`

```js
// input
const t = html`<div>
  <script type="text/markdown">
> quote ${() => { a(); b(); }}
  </script>
</div>`;

// ours
const t = html`<div>
  <script type="text/markdown">
    > quote ${() => {
        a();
        b();
      }}
  </script>
</div>`;

// prettier
const t = html`<div>
  <script type="text/markdown">
    > quote ${() => {
    >   a();
    >   b();
    > }}
  </script>
</div>`;
```

The lines of a `${}` that breaks inside a blockquote of the child are JS code, which takes the blockquote's `>` as spaces of its width.
Prettier prints the `>` on them, and the output does not parse.

## style-attribute-last-semicolon-comment

- Why: uniform-rule (comment presence never changes layout)
- Pin: `conformance/fixtures/html/style-attribute-last-semicolon-comment.html`

```html
<!-- input -->
<div style="color: red;"></div>
<div style="color: red; /* c */"></div>
<div style="color: red /* c */"></div>

<!-- ours -->
<div style="color: red"></div>
<div style="color: red /* c */"></div>
<div style="color: red /* c */"></div>

<!-- prettier -->
<div style="color: red"></div>
<div style="color: red; /* c */"></div>
<div style="color: red; /* c */"></div>
```

A `style` attribute's last declaration prints its `;` only when the attribute breaks, whether a comment follows or not.
Same rule as `crates/oxc_formatter_css/DIVERGENCES.md#commented-as-uncommented`;
the `;` is a terminator, so the comment may sit where it was (`crates/oxc_formatter_css/AGENTS.md` "Placement invariants").
Prettier prints the `;` when a comment follows: its last-declaration check counts the comment as a node.

## character-reference-in-code-as-written

- Why: semantics (the HTML parser reads `&amp;` as `&` before the code runs)
- Pin: `conformance/fixtures/html/character-reference-in-code-as-written.html`, `conformance/fixtures/js-in-vue/character-reference-in-interpolation-as-written.vue`

```html
<!-- input -->
<button onclick="x=a &amp; b">a</button>

<!-- ours -->
<button onclick="x=a &amp; b">a</button>

<!-- prettier -->
<button
  onclick="
    x = a & amp;
    b;
  "
>
  a
</button>
```

An attribute value formatted as code (`style`, `on*`, a Vue directive, an Angular `[x]`) prints as written when it holds a character reference, `&name;` or `&#…`:
its reader decodes the reference first (`x = a & b`), and the child would format its text as code.
`&quot;` and `&apos;` are read back before, so they still format.
A Vue or Angular `{{ }}` prints as written when it holds a reference to a quote (`&quot;`, `&apos;`, `&#34;`, `&#39;`), which its reader decodes first too, as the parser reads it (`Interpolation::decodes_quote`: Angular's with its `;`, Vue's as HTML's, `&quot` too):
a string re-quoted around one reads otherwise (`'&quot;'` printed `"&quot;"` reads `"""`); any other reference is text in a string, and no code elsewhere.
Prettier formats the text, which makes `amp` a name and its `;` the end of a statement.

## doctype-case-in-script

- Why: semantics (an html-in-js template is a JS string, and code reads its case; oxc#28793)
- Pin: `conformance/fixtures/html/doctype-case-in-script.html`

```html
<!-- input -->
<script>
  const page = html`<!DOCTYPE html>
    <html></html>`;
</script>

<!-- ours -->
<script>
  const page = html`<!DOCTYPE html>
    <html></html>`;
</script>

<!-- prettier -->
<script>
  const page = html`<!doctype html>
    <html></html>`;
</script>
```

An html-in-js doctype prints as written in every host (crates/oxc_formatter_htmlish/DIVERGENCES.md#doctype-case).
Prettier passes the host's file name to the embedded part, so it lowercases one in a `.html` / `.htm` host only.

## placeholder-case-in-child

- Why: semantics (Prettier prints a lowercased placeholder in place of the `${}` expression)
- Pin: `conformance/fixtures/html-in-js/placeholder-case-in-child.js`

```js
// input
const a = html`<style>a { ${b}: ${c} }</style>`;

// ours
const a = html`<style>
  a {
    ${b}: ${c};
  }
</style>`;

// prettier
const a = html`<style>
  a {
    prettier_html_placeholder_0_0_in_js: ${c};
  }
</style>`;
```

An html-in-js placeholder is an ASCII lowercase name (`HTML_PLACEHOLDER_PREFIX` in `oxc_formatter`), which CSS prints as written in a property name.
Prettier's has uppercase letters, which CSS lowercases there: Prettier no longer finds it, so the lowercased one stays in the output and `${b}` is lost.

## pre-like-template-expression

- Why: uniform-rule (same construct, same output: an expression outside `pre`-like content, whose lines indent from the line its `${` starts on; prettier/prettier#20355)
- Pin: `conformance/fixtures/html-in-js/pre-like-template-expression.js`, `conformance/fixtures/html-in-js/template-expression-indent.js`
- Conformance:
  - `externals/prettier/js/embeded/indention/19518.js`

```js
// input
html`
  <form>
    <textarea>
${foo({
  x: 1,
})}</textarea>
  </form>
`;

// ours
html`
  <form>
    <textarea>
${foo({
  x: 1,
})}</textarea>
  </form>
`;

// prettier
html`
  <form>
    <textarea>
${foo({
        x: 1,
      })}</textarea>
  </form>
`;
```

A `${}` expression in `pre`-like content (`pre`, `textarea`, ...) indents its lines from the whitespace its line starts with,
as an expression elsewhere does from the line its `${` starts on.
A line of that content prints from the root, so the expression aligns there (`oxc_formatter_htmlish`'s `write_pre_like_text`);
one on the line of an element before it (`<pre><b>x</b>${`) indents from that line, as elsewhere.
Prettier indents it by the elements around the content instead (prettier/prettier#19725, for idempotency),
which leaves `})` right of the `${` it closes.
Reformatting the expression changes no content: its source is code, not text in the element.

## dynamic-tag-name-end-tag

- Why: uniform-rule (same construct, same output: an element htm's `<//>` closes, which Prettier formats; prettier/prettier#17849)
- Pin: `conformance/fixtures/html-in-js/dynamic-tag-name.js`
- Conformance:
  - `externals/webawesome/button/button.ts`

```js
// input
html`<${For} each=${() => items}><li class="item">${() => content}</li><li class="item">more items</li></${For}>`;

// ours
html`<${For} each=${() => items}
  ><li class="item">${() => content}</li>
  <li class="item">more items</li></${For}
>`;

// prettier
html`<${For} each=${() => items}><li class="item">${() => content}</li><li class="item">more items</li></${For}>`;
```

An element whose tag name is a `${}` expression (lit's static `html`, Solid, htm) closes at an end tag named by one, as at htm's `<//>`, and is formatted the same.
Prettier gives each `${}` its own placeholder, so the end tag names another element than the start tag: its parser stops ("Unexpected closing tag") and the template stays as written.
The parser is told the placeholders, not the expressions (`oxc-htmlish-parser`'s `ParserOptions::template_placeholder`):
an end tag named by one closes the innermost element named by one, and such an element written `/>` closes there.

## svelte-expression-code-as-js

- Why: uniform-rule (a `{}`'s code lays out as JS wherever it is, a hug breaking at its delimiters as in every dialect)
- Pin: `conformance/fixtures/svelte/expression-code.svelte`, `conformance/fixtures/svelte/hugged-expression.svelte`
- Conformance:
  - `externals/appwrite-console/backupDatabaseAlert.svelte`
  - `externals/appwrite-console/billing/planComparisonBox.svelte`
  - `externals/appwrite-console/billing/usageRates.svelte`
  - `externals/appwrite-console/bottomModalAlert.svelte`
  - `externals/appwrite-console/columnSelector.svelte`
  - `externals/appwrite-console/filePicker.svelte`
  - `externals/appwrite-console/git/DirectoryItem.svelte`
  - `externals/appwrite-console/git/deploymentSource.svelte`
  - `externals/appwrite-console/modalSideCol.svelte`
  - `externals/appwrite-console/organizationUsageLimits.svelte`
  - `externals/appwrite-console/permissions/row.svelte`
  - `externals/appwrite-console/sidebar.svelte`
  - `externals/appwrite-console/sortButton.svelte`
  - `externals/appwrite-console/variables/createVariableModal.svelte`
  - `externals/plugin-svelte/long-attribute-value.svelte`
  - `externals/plugin-svelte/long-mustache-value.svelte`
  - `externals/shadcn-svelte/calendar/calendar-month-select.svelte`
  - `externals/shadcn-svelte/calendar/calendar-year-select.svelte`
  - `externals/shadcn-svelte/range-calendar/range-calendar-month-select.svelte`
  - `externals/shadcn-svelte/range-calendar/range-calendar-year-select.svelte`
  - `externals/plugin-svelte-printer/event-handler-comments.svelte`

```svelte
<!-- input -->
<input class:breaks={"some really long condition check happening here, longer than the line" ? true : false} />

<!-- ours -->
<input
  class:breaks={
    "some really long condition check happening here, longer than the line" ? true : false
  }
/>

<!-- prettier -->
<input
  class:breaks={"some really long condition check happening here, longer than the line"
    ? true
    : false}
/>
```

A `{}`'s code is JS, which JS lays out by JSX's container rule, as Astro's (DIVERGENCES.md#astro-expression-code-as-js): an attribute's value on its own lines when it breaks.
A hug, an element whose only child is a `{}` glued to both its tags (`oxc_formatter_htmlish`'s AGENTS.md "Interpolations"), `{@html}` and `{@render}` too,
breaks at its delimiters first, the code on lines of its own (`{@html⏎  code⏎}`), as in every dialect: Astro's (DIVERGENCES.md#astro-hug-breaks-at-braces), Vue's and Angular's `{{ }}`.
A `{}` is glued to its element's tags only where Svelte keeps the whitespace at their edges
(`pre`, `textarea`, `<svelte:options preserveWhitespace />`, `htmlWhitespaceSensitivity: "strict"`: `oxc_formatter_htmlish`'s AGENTS.md "What Svelte reads");
elsewhere it goes on a line of its own where the element breaks (`<a …>⏎  {linkText}⏎</a>`), as `prettier-plugin-svelte` prints it,
and its code lays out by JSX's container rule, as a `{}` that is no hug does anywhere.
`prettier-plugin-svelte` breaks the code where its own printer does.

## svelte-regex-start-in-parens

- Why: semantics (`prettier-plugin-svelte`'s `{/` reads as a block's closing tag)
- Pin: `conformance/fixtures/svelte/regex-start.svelte`, `conformance/fixtures/svelte/regex-start-ts.svelte`

```svelte
<!-- input -->
<p>{(/a/).source}</p>

<!-- ours -->
<p>{(/a/).source}</p>

<!-- prettier -->
<p>{/a/.source}</p>
```

A `{}` among children whose code starts with a regular expression keeps it in parens (`ExpressionRoot::regex_start_in_parens`), its code laid out as JS:
Svelte reads a `/` after the `{` as a block's closing tag (`{/if}`), whitespace between too, as JS reads a statement's leading `{` as a block, which keeps its parens too (`({}).a;`, Vue's `@click="({ a } = b)"`).
After a comment (`{/* c */ /a/.source}`), a marker (`{@html /a/.source}`), in a block's head or an attribute's `{}`, a `/` closes nothing, and the parens go as JS drops them.
`prettier-plugin-svelte` drops them: its output fails to compile (`Unexpected block closing tag`).

## svelte-pattern-quotes

- Why: uniform-rule (same construct, same output: a destructuring default in a `<script>`)
- Pin: `conformance/fixtures/svelte/pattern-quotes.svelte`
- Conformance:
  - `externals/plugin-svelte/each-await-block-destructuring.svelte`

```svelte
<!-- input -->
{#each arr as {  a,b =''}}
  {a}
{/each}
{#snippet row({  d =''})}
  {d}
{/snippet}

<!-- ours -->
{#each arr as { a, b = "" }}
  {a}
{/each}
{#snippet row({ d = "" })}
  {d}
{/snippet}

<!-- prettier -->
{#each arr as { a, b = '' }}
  {a}
{/each}
{#snippet row({ d = "" })}
  {d}
{/snippet}
```

A block's pattern is JS, its strings in the quote `singleQuote` picks, as in a `<script>`.
`prettier-plugin-svelte` keeps the quote written in an `{#each}`'s and an `{:then}` / `{:catch}`'s pattern,
where a snippet's parameters, `{@const}` and a `<script>` take `singleQuote`'s.

## svelte-script-generics-formatted

- Why: uniform-rule (same construct, same output: Vue's `<script generic>`)
- Pin: `conformance/fixtures/svelte/script-generics.svelte`

```svelte
<!-- input -->
<script lang="ts" generics="T extends   Record<string, 'a'>,K extends keyof T">
  let a = 1;
</script>

<!-- ours -->
<script lang="ts" generics="T extends Record<string, 'a'>, K extends keyof T">
  let a = 1;
</script>

<!-- prettier -->
<script lang="ts" generics="T extends   Record<string, 'a'>,K extends keyof T">
  let a = 1;
</script>
```

A root `<script generics>`'s value is TS type parameters, formatted as Vue's `<script generic>` is: its strings in `'`, as written under `embeddedLanguageFormatting: "off"`.
`prettier-plugin-svelte` prints it as written.

## svelte-attribute-code-quotes

- Why: uniform-rule (same construct, same output: Vue's and Angular's code in an attribute value)
- Pin: `conformance/fixtures/svelte/attribute-quotes.svelte`

```svelte
<!-- input -->
<p title="x {a ? "it's" : 'b'}">x</p>

<!-- ours -->
<p title="x {a ? 'it\'s' : 'b'}">x</p>

<!-- prettier -->
<p title="x {a ? "it's" : 'b'}">x</p>
```

The code of a `{}` in a quoted value, which the value's `"` quotes (crates/oxc_formatter_htmlish/DIVERGENCES.md#svelte-attribute-quotes), takes `'` for its strings, whatever `singleQuote` says,
escaping a `'` in one (`'it\'s'`), as Prettier prints a Vue directive's or an Angular binding's code: a `"` would end the value for an HTML reader.
`prettier-plugin-svelte` takes the quote with fewer escapes there, which Svelte reads, as it reads the `{}` unescaped.

## svelte-component-class-sorted

- Why: uniform-rule (a user option governs everywhere)
- Pin: `conformance/fixtures/svelte/sort-tailwindcss/component-class.svelte`, `conformance/fixtures/svelte/sort-tailwindcss-attributes/expressions.svelte`

```svelte
<!-- input (sortTailwindcss: {}) -->
<Button class="p-4 flex  bg-red-500">x</Button>

<!-- ours -->
<Button class="flex bg-red-500 p-4">x</Button>

<!-- prettier (prettier-plugin-tailwindcss) -->
<Button class="flex bg-red-500  p-4">x</Button>
```

A component's `class` is a prop Svelte passes on as written, which prints so, as Astro's (crates/oxc_formatter_htmlish/DIVERGENCES.md#astro-component-prop-as-written);
`sortTailwindcss` asks for its classes sorted, which changes the string, and `preserveWhitespace` decides its whitespace, as in every sorted class list (DIVERGENCES.md#tailwind-preserve-whitespace-class).
prettier-plugin-tailwindcss keeps a Svelte component's whitespace and collapses an element's, whatever `preserveWhitespace` says,
where it collapses a Vue component's by default.
The strings of a `class={…}` follow the same rule, a component's or an element's, their duplicates dropped as in any sorted class list; the plugin keeps both there.

## svelte-block-head-breaks

- Why: uniform-rule (a delimiter breaks before the code it holds: a hug's in every dialect, Angular's block parameters)
- Pin: `conformance/fixtures/svelte/block-head.svelte`
- Conformance:
  - `externals/appwrite-console/backupDatabaseAlert.svelte`
  - `externals/appwrite-console/billing/alerts/limitReached.svelte`
  - `externals/appwrite-console/billing/alerts/markedForDeletion.svelte`
  - `externals/appwrite-console/billing/alerts/newDevUpgradePro.svelte`
  - `externals/appwrite-console/billing/alerts/paymentAuthRequired.svelte`
  - `externals/appwrite-console/billing/alerts/paymentFailed.svelte`
  - `externals/appwrite-console/billing/alerts/paymentProcessing.svelte`
  - `externals/appwrite-console/csvExportBox.svelte`
  - `externals/appwrite-console/filters/content.svelte`
  - `externals/appwrite-console/filters/parsedTagList.svelte`
  - `externals/appwrite-console/filters/quickFilters.svelte`
  - `externals/appwrite-console/filters/quickfiltersSubMenu.svelte`
  - `externals/appwrite-console/git/DirectoryItem.svelte`
  - `externals/appwrite-console/git/deploymentSource.svelte`
  - `externals/appwrite-console/git/repositories.svelte`
  - `externals/appwrite-console/impersonation/picker.svelte`
  - `externals/appwrite-console/mfaChallengeFormList.svelte`
  - `externals/appwrite-console/navbar.svelte`
  - `externals/appwrite-console/progressBarBig.svelte`
  - `externals/plugin-svelte-printer/each-block-destructured-default-value.svelte`
  - `externals/plugin-svelte-printer/long-control-blocks-dont-break.svelte`
  - `externals/plugin-svelte-printer/nested-destructuring.svelte`

```svelte
<!-- input -->
{#if $organization?.$id && !$organization?.billingPlanDetails.usage && $readOnly && !hideRoutes.includes(page.url.pathname)}
  <p>x</p>
{/if}

<!-- ours -->
{#if
  $organization?.$id &&
  !$organization?.billingPlanDetails.usage &&
  $readOnly &&
  !hideRoutes.includes(page.url.pathname)
}
  <p>x</p>
{/if}

<!-- prettier -->
{#if $organization?.$id && !$organization?.billingPlanDetails.usage && $readOnly && !hideRoutes.includes(page.url.pathname)}
  <p>x</p>
{/if}
```

A block's head is JS laid out by the print width. It breaks at its delimiters first, as a hug does (`oxc_formatter_htmlish`'s AGENTS.md "Interpolations"),
the whole head on lines of its own, an `{#each}`'s pattern and key and a `{:then}`'s pattern too (`{#each⏎  xs as { a, b } (a)⏎}`);
its code breaks there only if it still does not fit, or where it must (a line comment, a block body, an object written expanded,
a pattern JS breaks as a parameter's: `{#each xs as {a: {b = 2, c}}}`, as `function f({a: {b = 2, c}}) {}`).
So its `}` parts the head from the branch's content, as Prettier's `) {` does for Angular's block parameters (`@if (⏎  a &&⏎  b⏎) {`).
`prettier-plugin-svelte` keeps a block's head on one line, however long: sveltejs/prettier-plugin-svelte#175 kept blocks out of breaking code,
after #170's thread found a head broken in its code (`{#await Promise.resolve(⏎  "asd"⏎) then b}`) and a destructuring broken up in it clunky.
Breaking at the delimiters first avoids both, and follows the print width, which sveltejs/prettier-plugin-svelte#490 asks for.
A block glued to an element before it takes no line break between them (it borrows no `>`), so where the line is long, its head breaks
(`</span>{#if⏎  !isLast⏎}<span>`), as a hug's opening tag fits up to the content's first break opportunity.
