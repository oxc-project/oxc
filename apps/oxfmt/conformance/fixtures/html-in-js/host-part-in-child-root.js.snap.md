# Input

`````js
// A `${}` keeps its own columns inside a root of the child: its template literal's value never moves

const fence = html`<div>
  <script type="text/markdown">
~~~text
${`first
last`}
~~~
  </script>
</div>`;

const listFence = html`<div>
  <script type="text/markdown">
- item

  ~~~text
  ${`first
last`}
  ~~~
  </script>
</div>`;

const formattedFence = html`<div>
  <script type="text/markdown">
\`\`\`js
foo(${`first
last`});
\`\`\`
  </script>
</div>`;

const listFormattedFence = html`<div>
  <script type="text/markdown">
- item

  \`\`\`js
  foo(${`first
last`});
  \`\`\`
  </script>
</div>`;

const afterNewline = html`<div>
  <script type="text/markdown">
~~~text
${`first
${foo({
  a: 1,
})}
last`}
~~~
  </script>
</div>`;

// The outer `${}` sits in an inner html-in-js template, in a code block of the child
const nested = html`<div>
  <script type="text/markdown">
- item

  ~~~js
  const u = html\`<b>${`first
last`}</b>\${inner}\`;
  ~~~
  </script>
</div>`;

`````

# Output

## `{"printWidth":80}`

`````js
// A `${}` keeps its own columns inside a root of the child: its template literal's value never moves

const fence = html`<div>
  <script type="text/markdown">
    \`\`\`text
    ${`first
last`}
    \`\`\`
  </script>
</div>`;

const listFence = html`<div>
  <script type="text/markdown">
    - item

      \`\`\`text
      ${`first
last`}
      \`\`\`
  </script>
</div>`;

const formattedFence = html`<div>
  <script type="text/markdown">
    \`\`\`js
    foo(
      ${`first
last`},
    );
    \`\`\`
  </script>
</div>`;

const listFormattedFence = html`<div>
  <script type="text/markdown">
    - item

      \`\`\`js
      foo(
        ${`first
last`},
      );
      \`\`\`
  </script>
</div>`;

const afterNewline = html`<div>
  <script type="text/markdown">
    \`\`\`text
    ${`first
${foo({
  a: 1,
})}
last`}
    \`\`\`
  </script>
</div>`;

// The outer `${}` sits in an inner html-in-js template, in a code block of the child
const nested = html`<div>
  <script type="text/markdown">
    - item

      \`\`\`js
      const u = html\`<b
          >${`first
last`}</b
        >\${inner}\`;
      \`\`\`
  </script>
</div>`;

`````

## `{"printWidth":100,"htmlWhitespaceSensitivity":"ignore"}`

`````js
// A `${}` keeps its own columns inside a root of the child: its template literal's value never moves

const fence = html`
  <div>
    <script type="text/markdown">
      \`\`\`text
      ${`first
last`}
      \`\`\`
    </script>
  </div>
`;

const listFence = html`
  <div>
    <script type="text/markdown">
      - item

        \`\`\`text
        ${`first
last`}
        \`\`\`
    </script>
  </div>
`;

const formattedFence = html`
  <div>
    <script type="text/markdown">
      \`\`\`js
      foo(
        ${`first
last`},
      );
      \`\`\`
    </script>
  </div>
`;

const listFormattedFence = html`
  <div>
    <script type="text/markdown">
      - item

        \`\`\`js
        foo(
          ${`first
last`},
        );
        \`\`\`
    </script>
  </div>
`;

const afterNewline = html`
  <div>
    <script type="text/markdown">
      \`\`\`text
      ${`first
${foo({
  a: 1,
})}
last`}
      \`\`\`
    </script>
  </div>
`;

// The outer `${}` sits in an inner html-in-js template, in a code block of the child
const nested = html`
  <div>
    <script type="text/markdown">
      - item

        \`\`\`js
        const u = html\`
          <b>
            ${`first
last`}
          </b>
          \${inner}
        \`;
        \`\`\`
    </script>
  </div>
`;

`````
