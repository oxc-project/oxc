# Input

`````svelte
<b class={"p-4 flex"}>x</b>
<b class={[" p-4   flex ", a && "flex m-2"]}>x</b>
<b class={{ "p-4 flex": a }}>x</b>
<b class={a ? "p-4 flex" : "flex m-2"}>x</b>
<b class={`p-4 flex b${a ? " flex m-2" : ""}`}>x</b>
<b class={"b" + " p-4 flex"}>x</b>
<b myClass={"p-4 flex"}>x</b>
<b myClass="{a ? 'p-4 flex' : 'flex m-2'}">x</b>
<Button class={"p-4 flex"} />
<Button class="{a ? 'p-4 flex' : 'flex m-2'}" />
<b title={"p-4 flex"} class:p-4={"p-4 flex"} {...{ class: "p-4 flex" }}>x</b>

`````

# Output

## `{"svelte":{},"sortTailwindcss":{"attributes":["myClass"],"functions":["cn"]}}`

`````svelte
<b class={"flex p-4"}>x</b>
<b class={["flex p-4", a && "m-2 flex"]}>x</b>
<b class={{ "flex p-4": a }}>x</b>
<b class={a ? "flex p-4" : "m-2 flex"}>x</b>
<b class={`flex p-4 b${a ? " m-2 flex" : ""}`}>x</b>
<b class={"b" + " flex p-4"}>x</b>
<b myClass={"flex p-4"}>x</b>
<b myClass={a ? "flex p-4" : "m-2 flex"}>x</b>
<Button class={"flex p-4"} />
<Button class={a ? "flex p-4" : "m-2 flex"} />
<b title={"p-4 flex"} class:p-4={"p-4 flex"} {...{ class: "p-4 flex" }}>x</b>

`````

## `{"svelte":{},"sortTailwindcss":{"attributes":["myClass"],"functions":["cn"],"preserveWhitespace":true}}`

`````svelte
<b class={"flex p-4"}>x</b>
<b class={[" flex   p-4 ", a && "m-2 flex"]}>x</b>
<b class={{ "flex p-4": a }}>x</b>
<b class={a ? "flex p-4" : "m-2 flex"}>x</b>
<b class={`flex p-4 b${a ? " m-2 flex" : ""}`}>x</b>
<b class={"b" + " flex p-4"}>x</b>
<b myClass={"flex p-4"}>x</b>
<b myClass={a ? "flex p-4" : "m-2 flex"}>x</b>
<Button class={"flex p-4"} />
<Button class={a ? "flex p-4" : "m-2 flex"} />
<b title={"p-4 flex"} class:p-4={"p-4 flex"} {...{ class: "p-4 flex" }}>x</b>

`````
