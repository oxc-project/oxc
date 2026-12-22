# externals/plugin-svelte/inline-element-content-on-own-lines.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -8,11 +8,10 @@
   </div>
 </section>
 
 <p>
-  Members can be added with email addresses from: <span class="font-medium">
-    @{domain}
-  </span>, and nothing else.
+  Members can be added with email addresses from:
+  <span class="font-medium">@{domain}</span>, and nothing else.
 </p>
 
 <Dialog.Title class="text-sm font-medium">
   Image {shown.number} of the photos taken today

`````

### Actual (oxfmt)

`````svelte
<section>
  <div>
    <div class="something">
      <span class="highlight">
        <strong>Some text that is long</strong><small>Some more text</small>
      </span>
    </div>
  </div>
</section>

<p>
  Members can be added with email addresses from:
  <span class="font-medium">@{domain}</span>, and nothing else.
</p>

<Dialog.Title class="text-sm font-medium">
  Image {shown.number} of the photos taken today
</Dialog.Title>

`````

### Expected (prettier)

`````svelte
<section>
  <div>
    <div class="something">
      <span class="highlight">
        <strong>Some text that is long</strong><small>Some more text</small>
      </span>
    </div>
  </div>
</section>

<p>
  Members can be added with email addresses from: <span class="font-medium">
    @{domain}
  </span>, and nothing else.
</p>

<Dialog.Title class="text-sm font-medium">
  Image {shown.number} of the photos taken today
</Dialog.Title>

`````

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -9,9 +9,10 @@
   </div>
 </section>
 
 <p>
-  Members can be added with email addresses from: <span class="font-medium">@{domain}</span>
+  Members can be added with email addresses from:
+  <span class="font-medium">@{domain}</span>
   , and nothing else.
 </p>
 
 <Dialog.Title class="text-sm font-medium">Image {shown.number} of the photos taken today</Dialog.Title>

`````

### Actual (oxfmt)

`````svelte
<section>
  <div>
    <div class="something">
      <span class="highlight">
        <strong>Some text that is long</strong>
        <small>Some more text</small>
      </span>
    </div>
  </div>
</section>

<p>
  Members can be added with email addresses from:
  <span class="font-medium">@{domain}</span>
  , and nothing else.
</p>

<Dialog.Title class="text-sm font-medium">Image {shown.number} of the photos taken today</Dialog.Title>

`````

### Expected (prettier)

`````svelte
<section>
  <div>
    <div class="something">
      <span class="highlight">
        <strong>Some text that is long</strong>
        <small>Some more text</small>
      </span>
    </div>
  </div>
</section>

<p>
  Members can be added with email addresses from: <span class="font-medium">@{domain}</span>
  , and nothing else.
</p>

<Dialog.Title class="text-sm font-medium">Image {shown.number} of the photos taken today</Dialog.Title>

`````
