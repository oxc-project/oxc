# externals/plugin-astro/other/expression-multiple-roots/input.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,36 +1,26 @@
 {hello ?? (
-  <>
-    <div></div>
-    <div></div>
-  </>
+  <div></div>
+  <div></div>
 )}
 
 {hello ? (
-  <>
-    <div></div>
-    <div></div>
-  </>
+  <div></div>
+  <div></div>
 ) : (
-  <>
-    <span></span>
-    <span></span>
-  </>
+  <span></span>
+  <span></span>
 )}
 
 {[].map((value) => (
-  <>
-    <div>{value}</div>
-    <h1>{value}</h1>
-  </>
+  <div>{value}</div>
+  <h1>{value}</h1>
 ))}
 
 {[].map((value) => {
   console.log(value);
 
   return (
-    <>
-      <div></div>
-      <h1></h1>
-    </>
+    <div></div>
+    <h1></h1>
   );
 })}

`````

### Actual (oxfmt)

`````astro
{hello ?? (
  <div></div>
  <div></div>
)}

{hello ? (
  <div></div>
  <div></div>
) : (
  <span></span>
  <span></span>
)}

{[].map((value) => (
  <div>{value}</div>
  <h1>{value}</h1>
))}

{[].map((value) => {
  console.log(value);

  return (
    <div></div>
    <h1></h1>
  );
})}

`````

### Expected (prettier)

`````astro
{hello ?? (
  <>
    <div></div>
    <div></div>
  </>
)}

{hello ? (
  <>
    <div></div>
    <div></div>
  </>
) : (
  <>
    <span></span>
    <span></span>
  </>
)}

{[].map((value) => (
  <>
    <div>{value}</div>
    <h1>{value}</h1>
  </>
))}

{[].map((value) => {
  console.log(value);

  return (
    <>
      <div></div>
      <h1></h1>
    </>
  );
})}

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
@@ -1,25 +1,25 @@
 {hello ?? (
-  <><div></div>
-    <div></div></>
+  <div></div>
+  <div></div>
 )}
 
 {hello ? (
-  <><div></div>
-    <div></div></>
+  <div></div>
+  <div></div>
 ) : (
-  <><span></span><span></span></>
+  <span></span><span></span>
 )}
 
 {[].map((value) => (
-  <><div>{value}</div>
-    <h1>{value}</h1></>
+  <div>{value}</div>
+  <h1>{value}</h1>
 ))}
 
 {[].map((value) => {
   console.log(value)
 
   return (
-    <><div></div>
-      <h1></h1></>
+    <div></div>
+    <h1></h1>
   )
 })}

`````

### Actual (oxfmt)

`````astro
{hello ?? (
  <div></div>
  <div></div>
)}

{hello ? (
  <div></div>
  <div></div>
) : (
  <span></span><span></span>
)}

{[].map((value) => (
  <div>{value}</div>
  <h1>{value}</h1>
))}

{[].map((value) => {
  console.log(value)

  return (
    <div></div>
    <h1></h1>
  )
})}

`````

### Expected (prettier)

`````astro
{hello ?? (
  <><div></div>
    <div></div></>
)}

{hello ? (
  <><div></div>
    <div></div></>
) : (
  <><span></span><span></span></>
)}

{[].map((value) => (
  <><div>{value}</div>
    <h1>{value}</h1></>
))}

{[].map((value) => {
  console.log(value)

  return (
    <><div></div>
      <h1></h1></>
  )
})}

`````
