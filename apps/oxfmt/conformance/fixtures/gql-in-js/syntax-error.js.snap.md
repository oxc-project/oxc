# Input

`````js
// Invalid GraphQL: neither Rust nor Prettier can parse it.
// Both sides must leave the template content as-is.
const broken = gql`
  query {
    user(   id:
  }
`;

// Valid template after a broken one, to ensure the failure does not leak.
const ok = gql`
  query {   user( id : 5 ) { name }  }
`;

// Only insignificant commas: nothing to print, so the template stays as-is too.
const comma = gql`,`;
const commaBetween = gql`${a},${b}`;

`````

# Output

## `{"printWidth":80}`

`````js
// Invalid GraphQL: neither Rust nor Prettier can parse it.
// Both sides must leave the template content as-is.
const broken = gql`
  query {
    user(   id:
  }
`;

// Valid template after a broken one, to ensure the failure does not leak.
const ok = gql`
  query {
    user(id: 5) {
      name
    }
  }
`;

// Only insignificant commas: nothing to print, so the template stays as-is too.
const comma = gql`,`;
const commaBetween = gql`${a},${b}`;

`````

## `{"printWidth":100}`

`````js
// Invalid GraphQL: neither Rust nor Prettier can parse it.
// Both sides must leave the template content as-is.
const broken = gql`
  query {
    user(   id:
  }
`;

// Valid template after a broken one, to ensure the failure does not leak.
const ok = gql`
  query {
    user(id: 5) {
      name
    }
  }
`;

// Only insignificant commas: nothing to print, so the template stays as-is too.
const comma = gql`,`;
const commaBetween = gql`${a},${b}`;

`````
