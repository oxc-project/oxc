// A `${}` breaking inside a blockquote of the child: its lines are JS, the `>` no part of them
const quote = html`<div>
  <script type="text/markdown">
> quote ${() => { a(); b(); }}
> ${`first
last`}
  </script>
</div>`;
