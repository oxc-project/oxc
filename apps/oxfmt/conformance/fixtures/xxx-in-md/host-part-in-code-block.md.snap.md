# Input

`````md
- item

  ```js
  const t = html`<div>
  <script type="text/markdown">
  ~~~text
  ${`first
  last`}
  ~~~
  </script>
  </div>`;
  ```

`````

# Output

## `{"printWidth":80}`

`````md
- item

  ```js
  const t = html`<div>
    <script type="text/markdown">
      \`\`\`text
      ${`first
  last`}
      \`\`\`
    </script>
  </div>`;
  ```

`````
