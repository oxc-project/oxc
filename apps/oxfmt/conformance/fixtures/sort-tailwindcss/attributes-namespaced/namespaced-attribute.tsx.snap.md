# Input

`````tsx
const A = <div ns:classes="p-4 flex" ns:other="p-4 flex" class:list={["p-4 flex"]}>Hello</div>;

`````

# Output

## `{"sortTailwindcss":{"attributes":["ns:classes"]}}`

`````tsx
const A = (
  <div ns:classes="flex p-4" ns:other="p-4 flex" class:list={["p-4 flex"]}>
    Hello
  </div>
);

`````
