# Input

`````ts
// A `\$` right before `{{ }}` or an ICU `{` stays escaped:
// the `$` and the `{` are printed from two texts, escaped as a `${` all the same
@Component({ template: `<span>\${{ price }}</span>` })
class Text {}

@Component({ template: `<span>US\${{ price }} \${{ tax }} and ${raw}</span>` })
class Expression {}

@Component({ template: `<span>\${count, plural, =0 {none} other {many}}</span>` })
class Icu {}

// No `${` in between: no escape
@Component({ template: `<span>$ {{ price }} {{ price }}$</span>` })
class Apart {}

`````

# Output

## `{"printWidth":80}`

`````ts
// A `\$` right before `{{ }}` or an ICU `{` stays escaped:
// the `$` and the `{` are printed from two texts, escaped as a `${` all the same
@Component({ template: `<span>\${{ price }}</span>` })
class Text {}

@Component({ template: `<span>US\${{ price }} \${{ tax }} and ${raw}</span>` })
class Expression {}

@Component({
  template: `<span>\${count, plural, =0 {none} other {many}}</span>`,
})
class Icu {}

// No `${` in between: no escape
@Component({ template: `<span>$ {{ price }} {{ price }}$</span>` })
class Apart {}

`````

## `{"printWidth":100,"htmlWhitespaceSensitivity":"ignore"}`

`````ts
// A `\$` right before `{{ }}` or an ICU `{` stays escaped:
// the `$` and the `{` are printed from two texts, escaped as a `${` all the same
@Component({
  template: `
    <span>\${{ price }}</span>
  `,
})
class Text {}

@Component({
  template: `
    <span>US\${{ price }} \${{ tax }} and ${raw}</span>
  `,
})
class Expression {}

@Component({
  template: `
    <span>
      $
      {count, plural, =0 {none} other {many}}
    </span>
  `,
})
class Icu {}

// No `${` in between: no escape
@Component({
  template: `
    <span>$ {{ price }} {{ price }}$</span>
  `,
})
class Apart {}

`````
