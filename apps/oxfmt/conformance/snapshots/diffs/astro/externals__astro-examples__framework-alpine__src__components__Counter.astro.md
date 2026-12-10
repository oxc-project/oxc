# externals/astro-examples/framework-alpine/src/components/Counter.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -10,9 +10,9 @@
 ---
 
 <div class="counter" x-data={`{ count: ${initialCount} }`}>
   <button x-on:click="count--">-</button>
-  <pre x-text="count">{ initialCount }</pre>
+  <pre x-text="count">{initialCount}</pre>
   <button x-on:click="count++">+</button>
 </div>
 
 <div class="counter-message">

`````

### Actual (oxfmt)

`````astro
---
// Full Astro Component Syntax:
// https://docs.astro.build/basics/astro-components/

interface Props {
  initialCount?: number;
}

const { initialCount = 0 } = Astro.props;
---

<div class="counter" x-data={`{ count: ${initialCount} }`}>
  <button x-on:click="count--">-</button>
  <pre x-text="count">{initialCount}</pre>
  <button x-on:click="count++">+</button>
</div>

<div class="counter-message">
  <slot />
</div>

<style>
  .counter {
    display: grid;
    font-size: 2em;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    margin-top: 2em;
    place-items: center;
  }

  .counter-message {
    text-align: center;
  }
</style>

`````

### Expected (prettier)

`````astro
---
// Full Astro Component Syntax:
// https://docs.astro.build/basics/astro-components/

interface Props {
  initialCount?: number;
}

const { initialCount = 0 } = Astro.props;
---

<div class="counter" x-data={`{ count: ${initialCount} }`}>
  <button x-on:click="count--">-</button>
  <pre x-text="count">{ initialCount }</pre>
  <button x-on:click="count++">+</button>
</div>

<div class="counter-message">
  <slot />
</div>

<style>
  .counter {
    display: grid;
    font-size: 2em;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    margin-top: 2em;
    place-items: center;
  }

  .counter-message {
    text-align: center;
  }
</style>

`````

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -10,9 +10,9 @@
 ---
 
 <div class="counter" x-data={`{ count: ${initialCount} }`}>
   <button x-on:click="count--">-</button>
-  <pre x-text="count">{ initialCount }</pre>
+  <pre x-text="count">{initialCount}</pre>
   <button x-on:click="count++">+</button>
 </div>
 
 <div class="counter-message">

`````

### Actual (oxfmt)

`````astro
---
// Full Astro Component Syntax:
// https://docs.astro.build/basics/astro-components/

interface Props {
  initialCount?: number
}

const { initialCount = 0 } = Astro.props
---

<div class="counter" x-data={`{ count: ${initialCount} }`}>
  <button x-on:click="count--">-</button>
  <pre x-text="count">{initialCount}</pre>
  <button x-on:click="count++">+</button>
</div>

<div class="counter-message">
  <slot />
</div>

<style>
  .counter {
    display: grid;
    font-size: 2em;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    margin-top: 2em;
    place-items: center;
  }

  .counter-message {
    text-align: center;
  }
</style>

`````

### Expected (prettier)

`````astro
---
// Full Astro Component Syntax:
// https://docs.astro.build/basics/astro-components/

interface Props {
  initialCount?: number
}

const { initialCount = 0 } = Astro.props
---

<div class="counter" x-data={`{ count: ${initialCount} }`}>
  <button x-on:click="count--">-</button>
  <pre x-text="count">{ initialCount }</pre>
  <button x-on:click="count++">+</button>
</div>

<div class="counter-message">
  <slot />
</div>

<style>
  .counter {
    display: grid;
    font-size: 2em;
    grid-template-columns: repeat(3, minmax(0, 1fr));
    margin-top: 2em;
    place-items: center;
  }

  .counter-message {
    text-align: center;
  }
</style>

`````
