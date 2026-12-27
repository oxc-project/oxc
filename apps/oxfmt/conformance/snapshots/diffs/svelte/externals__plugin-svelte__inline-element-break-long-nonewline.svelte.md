# externals/plugin-svelte/inline-element-break-long-nonewline.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -3,9 +3,10 @@
     looooooooooong
   </span>looooooooooonglooooooooooonglooooooooooonglooooooooooonglooooooooooong<span>
     <span>hi</span><span>hi</span>
   </span>
-</span> <span>hi</span>
+</span>
+<span>hi</span>
 <div>
   <span>
     <span>
       looooooooooong

`````

### Actual (oxfmt)

`````svelte
<span>
  <span>
    looooooooooong
  </span>looooooooooonglooooooooooonglooooooooooonglooooooooooonglooooooooooong<span>
    <span>hi</span><span>hi</span>
  </span>
</span>
<span>hi</span>
<div>
  <span>
    <span>
      looooooooooong
    </span>looooooooooonglooooooooooonglooooooooooonglooooooooooonglooooooooooong<span>
      <span>hi</span><span>hi</span>
    </span>
  </span><span>hi</span>
  <span>
    <span>
      looooooooooong
    </span>looooooooooonglooooooooooonglooooooooooonglooooooooooonglooooooooooong<span>
      <span>hi</span><span>hi</span>
    </span>
  </span>
</div>
<span>
  <span>
    looooooooooong
  </span>looooooooooonglooooooooooonglooooooooooonglooooooooooonglooooooooooong<span>
    <span>hi</span><span>hi</span>
  </span>
</span>

`````

### Expected (prettier)

`````svelte
<span>
  <span>
    looooooooooong
  </span>looooooooooonglooooooooooonglooooooooooonglooooooooooonglooooooooooong<span>
    <span>hi</span><span>hi</span>
  </span>
</span> <span>hi</span>
<div>
  <span>
    <span>
      looooooooooong
    </span>looooooooooonglooooooooooonglooooooooooonglooooooooooonglooooooooooong<span>
      <span>hi</span><span>hi</span>
    </span>
  </span><span>hi</span>
  <span>
    <span>
      looooooooooong
    </span>looooooooooonglooooooooooonglooooooooooonglooooooooooonglooooooooooong<span>
      <span>hi</span><span>hi</span>
    </span>
  </span>
</div>
<span>
  <span>
    looooooooooong
  </span>looooooooooonglooooooooooonglooooooooooonglooooooooooonglooooooooooong<span>
    <span>hi</span><span>hi</span>
  </span>
</span>

`````
