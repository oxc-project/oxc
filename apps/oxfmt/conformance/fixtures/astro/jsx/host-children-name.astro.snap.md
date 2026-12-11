# Input

`````astro
<div><oxfmt_js_children>hello</oxfmt_js_children></div>
{a && <oxfmt_js_children>x</oxfmt_js_children>}

`````

# Output

## `{"printWidth":80,"astro":{}}`

`````astro
<div>
  <oxfmt_js_children>hello</oxfmt_js_children>
</div>
{a && <oxfmt_js_children>x</oxfmt_js_children>}

`````
