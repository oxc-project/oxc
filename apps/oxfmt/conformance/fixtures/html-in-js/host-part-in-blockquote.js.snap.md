# Input

`````js
// A `${}` breaking inside a blockquote of the child: its lines are JS, the `>` no part of them
const quote = html`<div>
  <script type="text/markdown">
> quote ${() => { a(); b(); }}
> ${`first
last`}
  </script>
</div>`;

`````

# Output

## `{"printWidth":80}`

`````js
// A `${}` breaking inside a blockquote of the child: its lines are JS, the `>` no part of them
const quote = html`<div>
  <script type="text/markdown">
    > quote ${() => {
        a();
        b();
      }}
    > ${`first
last`}
  </script>
</div>`;

`````

## `{"printWidth":100,"htmlWhitespaceSensitivity":"ignore"}`

`````js
// A `${}` breaking inside a blockquote of the child: its lines are JS, the `>` no part of them
const quote = html`
  <div>
    <script type="text/markdown">
      > quote ${() => {
          a();
          b();
        }}
      > ${`first
last`}
    </script>
  </div>
`;

`````
