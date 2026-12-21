# Input

`````js
// A broken `${}` holding comments
html`
${
      foo
  /* comment */
}
`;

`````

# Output

## `{"printWidth":80}`

`````js
// A broken `${}` holding comments
html`
  ${
    foo
    /* comment */
  }
`;

`````

## `{"printWidth":100}`

`````js
// A broken `${}` holding comments
html`
  ${
    foo
    /* comment */
  }
`;

`````
