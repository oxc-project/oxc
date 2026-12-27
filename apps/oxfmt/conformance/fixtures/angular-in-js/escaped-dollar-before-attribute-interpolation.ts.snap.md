# Input

`````ts
@Component({ template: `<span title="\${{ price }}">x</span>` })
class Attribute {}

`````

# Output

## `{"printWidth":80}`

`````ts
@Component({ template: `<span title="\${{ price }}">x</span>` })
class Attribute {}

`````

## `{"printWidth":100,"htmlWhitespaceSensitivity":"ignore"}`

`````ts
@Component({
  template: `
    <span title="\${{ price }}">x</span>
  `,
})
class Attribute {}

`````
