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
<pre class='content-["x"]' style='font-family: "Foo Bar"'>x</pre>
<div onclick="f('a')" style="content: 'it&quot;s'"></div>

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
<pre class="content-[&quot;x&quot;]" style="font-family: &quot;Foo Bar&quot;">
x</pre>
<div onclick="f('a')" style="content: 'it&quot;s'"></div>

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
<pre class="content-[&quot;x&quot;]" style="font-family: &quot;Foo Bar&quot;">
x</pre>
<div onclick="f('a')" style="content: 'it&quot;s'"></div>

`````
