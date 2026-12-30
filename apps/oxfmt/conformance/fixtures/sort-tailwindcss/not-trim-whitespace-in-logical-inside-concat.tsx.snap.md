# Input

`````tsx
const A = <div className={"btn" + (a && " p-4 flex")} />;
const B = <div className={(a || "p-4 flex ") + "btn"} />;
const C = <div className={"btn" + (a ?? (b && ` p-4 flex`))} />;

`````

# Output

## `{"sortTailwindcss":{}}`

`````tsx
const A = <div className={"btn" + (a && " flex p-4")} />;
const B = <div className={(a || "flex p-4 ") + "btn"} />;
const C = <div className={"btn" + (a ?? (b && ` flex p-4`))} />;

`````
