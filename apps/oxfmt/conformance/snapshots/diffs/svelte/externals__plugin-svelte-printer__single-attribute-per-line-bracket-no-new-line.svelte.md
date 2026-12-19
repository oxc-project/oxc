# externals/plugin-svelte-printer/single-attribute-per-line-bracket-no-new-line.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -11,9 +11,9 @@
 <div id="x" class="y" animate:flip use:autofocus {...props}>Copy</div>
 
 <div id="x">Copy</div>
 
-<span id="x" class="y"> Copy </span>
+<span id="x" class="y">Copy</span>
 
 <div id="x" class:y={true} style:marginLeft="4px" on:click={onClick}></div>
 
 <svelte:body

`````

### Actual (oxfmt)

`````svelte
<svelte:options immutable={true} accessors={true} />

<script type="typescript" module>
  const hi = "";
</script>

<script type="typescript">
  const hi = "";
</script>

<div id="x" class="y" animate:flip use:autofocus {...props}>Copy</div>

<div id="x">Copy</div>

<span id="x" class="y">Copy</span>

<div id="x" class:y={true} style:marginLeft="4px" on:click={onClick}></div>

<svelte:body
  on:mouseenter={handleMouseenter}
  on:mouseleave={handleMouseleave}
/>

<svelte:component this={component} foo={bar} />

<svelte:component this={component} />

<svelte:element this={tag} on:click={handler}>Foo</svelte:element>

<svelte:fragment slot="named" let:foo>
  <p>hi</p>
</svelte:fragment>

<svelte:window on:event={handler} bind:prop={value} />

`````

### Expected (prettier)

`````svelte
<svelte:options immutable={true} accessors={true} />

<script type="typescript" module>
  const hi = "";
</script>

<script type="typescript">
  const hi = "";
</script>

<div id="x" class="y" animate:flip use:autofocus {...props}>Copy</div>

<div id="x">Copy</div>

<span id="x" class="y"> Copy </span>

<div id="x" class:y={true} style:marginLeft="4px" on:click={onClick}></div>

<svelte:body
  on:mouseenter={handleMouseenter}
  on:mouseleave={handleMouseleave}
/>

<svelte:component this={component} foo={bar} />

<svelte:component this={component} />

<svelte:element this={tag} on:click={handler}>Foo</svelte:element>

<svelte:fragment slot="named" let:foo>
  <p>hi</p>
</svelte:fragment>

<svelte:window on:event={handler} bind:prop={value} />

`````
