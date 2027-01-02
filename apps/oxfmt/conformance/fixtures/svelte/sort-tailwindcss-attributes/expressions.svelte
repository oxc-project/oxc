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
