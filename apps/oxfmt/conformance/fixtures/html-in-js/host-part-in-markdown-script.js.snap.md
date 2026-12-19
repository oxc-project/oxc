# Input

`````js
// A `${}` in a dedented Markdown body keeps its own columns: its template literal's value never moves
const t = html`<div>
  <script type="text/markdown">
    # Title

    ${`first
last`}
  </script>
</div>`;

`````

# Output

## `{"printWidth":80}`

`````js
// A `${}` in a dedented Markdown body keeps its own columns: its template literal's value never moves
const t = html`<div>
  <script type="text/markdown">
    # Title

    ${`first
last`}
  </script>
</div>`;

`````

## `{"printWidth":100,"htmlWhitespaceSensitivity":"ignore"}`

`````js
// A `${}` in a dedented Markdown body keeps its own columns: its template literal's value never moves
const t = html`
  <div>
    <script type="text/markdown">
      # Title

      ${`first
last`}
    </script>
  </div>
`;

`````
