# Input

`````astro
<pre title="one" class="a  b" data-x="it's">x</pre>
<textarea name="a"></textarea>
<div is:raw class="r">{x}</div>
<div style="color:red" onclick="f()" title="t"></div>
<img srcset="a.png 1x,b.png 2x" alt="x" />
<div data-x='a"b' title=one></div>
<iframe allow="fullscreen; autoplay"></iframe>
<button onclick="f({'a':1})">Go</button>
<button onclick="html`<b>It\x27s</b>`">Go</button>

`````

# Output

## `{"printWidth":80,"jsxSingleQuote":true,"astro":{"compressHTML":"html"}}`

`````astro
<pre title="one" class="a b" data-x="it's">x</pre>
<textarea name="a"></textarea>
<div is:raw class="r">{x}</div>
<div style="color: red" onclick="f()" title="t"></div>
<img srcset="a.png 1x, b.png 2x" alt="x" />
<div data-x='a"b' title="one"></div>
<iframe allow="fullscreen; autoplay"></iframe>
<button onclick="f({ a: 1 })">Go</button>
<button onclick="html`<b>It's</b>`">Go</button>

`````

## `{"printWidth":80,"jsxSingleQuote":true,"astro":{"compressHTML":"none"}}`

`````astro
<pre title="one" class="a b" data-x="it's">x</pre>
<textarea name="a"></textarea>
<div is:raw class="r">{x}</div>
<div style="color: red" onclick="f()" title="t"></div>
<img srcset="a.png 1x, b.png 2x" alt="x" />
<div data-x='a"b' title="one"></div>
<iframe allow="fullscreen; autoplay"></iframe>
<button onclick="f({ a: 1 })">Go</button>
<button onclick="html`<b>It's</b>`">Go</button>

`````
