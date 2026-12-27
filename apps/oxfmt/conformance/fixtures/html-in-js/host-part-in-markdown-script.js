// A `${}` in a dedented Markdown body keeps its own columns: its template literal's value never moves
const t = html`<div>
  <script type="text/markdown">
    # Title

    ${`first
last`}
  </script>
</div>`;
