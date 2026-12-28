# Input

`````js
const only = gql`
    # a \` b


    # c \${d}
  # e
`;

`````

# Output

## `{"printWidth":80}`

`````js
const only = gql`
  # a \` b

  # c \${d}
  # e
`;

`````

## `{"printWidth":100}`

`````js
const only = gql`
  # a \` b

  # c \${d}
  # e
`;

`````
