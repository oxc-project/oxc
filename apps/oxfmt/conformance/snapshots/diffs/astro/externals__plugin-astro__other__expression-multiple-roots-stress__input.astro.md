# externals/plugin-astro/other/expression-multiple-roots-stress/input.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -3,70 +3,56 @@
     return [<div></div>, <div></div>, <div></div>, <div></div>];
   }),
   [].map((something) => {
     return (
-      <>
-        <div></div>
-        <div></div>
-        <div></div>
-        <div></div>
-      </>
+      <div></div>
+      <div></div>
+      <div></div>
+      <div></div>
     );
   }),
   [].map((something) => {
     return (
       (
-        <>
-          <div></div>
-          <div></div>
-          <div></div>
-          <div></div>
-        </>
+        <div></div>
+        <div></div>
+        <div></div>
+        <div></div>
       ) +
       (
-        <>
-          <div></div>
-          <div></div>
-          <div></div>
-          <div></div>
-        </>
+        <div></div>
+        <div></div>
+        <div></div>
+        <div></div>
       )
     );
   }),
   [].map((something) => {
     return (
       (
-        <>
+        <div></div>
+        <div></div>
+        <div></div>
+        <div></div>
+      ) +
+      {
+        something: (
           <div></div>
           <div></div>
           <div></div>
           <div></div>
-        </>
-      ) +
-      {
-        something: (
-          <>
-            <div></div>
-            <div></div>
-            <div></div>
-            <div></div>
-          </>
         ),
       }
     );
   }),
 
-  <>
-    <div></div>
-    <div></div>
-    <div></div>
-    <div></div>
-  </>,
+  <div></div>
+  <div></div>
+  <div></div>
+  <div></div>,
 ])}
 
 {
-  <>
-    <div></div>
-    <div></div>
-    <div></div>
-  </>
+  <div></div>
+  <div></div>
+  <div></div>
 }

`````

### Actual (oxfmt)

`````astro
{Promise.all([
  [].map((something) => {
    return [<div></div>, <div></div>, <div></div>, <div></div>];
  }),
  [].map((something) => {
    return (
      <div></div>
      <div></div>
      <div></div>
      <div></div>
    );
  }),
  [].map((something) => {
    return (
      (
        <div></div>
        <div></div>
        <div></div>
        <div></div>
      ) +
      (
        <div></div>
        <div></div>
        <div></div>
        <div></div>
      )
    );
  }),
  [].map((something) => {
    return (
      (
        <div></div>
        <div></div>
        <div></div>
        <div></div>
      ) +
      {
        something: (
          <div></div>
          <div></div>
          <div></div>
          <div></div>
        ),
      }
    );
  }),

  <div></div>
  <div></div>
  <div></div>
  <div></div>,
])}

{
  <div></div>
  <div></div>
  <div></div>
}

`````

### Expected (prettier)

`````astro
{Promise.all([
  [].map((something) => {
    return [<div></div>, <div></div>, <div></div>, <div></div>];
  }),
  [].map((something) => {
    return (
      <>
        <div></div>
        <div></div>
        <div></div>
        <div></div>
      </>
    );
  }),
  [].map((something) => {
    return (
      (
        <>
          <div></div>
          <div></div>
          <div></div>
          <div></div>
        </>
      ) +
      (
        <>
          <div></div>
          <div></div>
          <div></div>
          <div></div>
        </>
      )
    );
  }),
  [].map((something) => {
    return (
      (
        <>
          <div></div>
          <div></div>
          <div></div>
          <div></div>
        </>
      ) +
      {
        something: (
          <>
            <div></div>
            <div></div>
            <div></div>
            <div></div>
          </>
        ),
      }
    );
  }),

  <>
    <div></div>
    <div></div>
    <div></div>
    <div></div>
  </>,
])}

{
  <>
    <div></div>
    <div></div>
    <div></div>
  </>
}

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
@@ -2,57 +2,45 @@
   [].map((something) => {
     return [<div></div>, <div></div>, <div></div>, <div></div>]
   }),
   [].map((something) => {
-    return (
-      <><div></div>
-        <div></div>
-        <div></div>
-        <div></div></>
-    )
+    return <div></div>
+    <div></div>
+    <div></div>
+    <div></div>
   }),
   [].map((something) => {
     return (
-      (
-        <><div></div>
-          <div></div>
-          <div></div>
-          <div></div></>
-      ) +
-      (
-        <><div></div>
-          <div></div>
-          <div></div>
-          <div></div></>
-      )
+      <div></div>
+      <div></div>
+      <div></div>
+      <div></div> +
+      <div></div>
+      <div></div>
+      <div></div>
+      <div></div>
     )
   }),
   [].map((something) => {
     return (
-      (
-        <><div></div>
-          <div></div>
-          <div></div>
-          <div></div></>
-      ) +
+      <div></div>
+      <div></div>
+      <div></div>
+      <div></div> +
       {
-        something: (
-          <><div></div>
-            <div></div>
-            <div></div>
-            <div></div></>
-        ),
+        something: <div></div>
+        <div></div>
+        <div></div>
+        <div></div>,
       }
     )
   }),
 
-  <><div></div>
-    <div></div>
-    <div></div>
-    <div></div></>,
+  <div></div>
+  <div></div>
+  <div></div>
+  <div></div>,
 ])}
 
-{
-  <><div></div>
-    <div></div>
-    <div></div></>
-}
+{<div></div>
+<div></div>
+<div></div>}

`````

### Actual (oxfmt)

`````astro
{Promise.all([
  [].map((something) => {
    return [<div></div>, <div></div>, <div></div>, <div></div>]
  }),
  [].map((something) => {
    return <div></div>
    <div></div>
    <div></div>
    <div></div>
  }),
  [].map((something) => {
    return (
      <div></div>
      <div></div>
      <div></div>
      <div></div> +
      <div></div>
      <div></div>
      <div></div>
      <div></div>
    )
  }),
  [].map((something) => {
    return (
      <div></div>
      <div></div>
      <div></div>
      <div></div> +
      {
        something: <div></div>
        <div></div>
        <div></div>
        <div></div>,
      }
    )
  }),

  <div></div>
  <div></div>
  <div></div>
  <div></div>,
])}

{<div></div>
<div></div>
<div></div>}

`````

### Expected (prettier)

`````astro
{Promise.all([
  [].map((something) => {
    return [<div></div>, <div></div>, <div></div>, <div></div>]
  }),
  [].map((something) => {
    return (
      <><div></div>
        <div></div>
        <div></div>
        <div></div></>
    )
  }),
  [].map((something) => {
    return (
      (
        <><div></div>
          <div></div>
          <div></div>
          <div></div></>
      ) +
      (
        <><div></div>
          <div></div>
          <div></div>
          <div></div></>
      )
    )
  }),
  [].map((something) => {
    return (
      (
        <><div></div>
          <div></div>
          <div></div>
          <div></div></>
      ) +
      {
        something: (
          <><div></div>
            <div></div>
            <div></div>
            <div></div></>
        ),
      }
    )
  }),

  <><div></div>
    <div></div>
    <div></div>
    <div></div></>,
])}

{
  <><div></div>
    <div></div>
    <div></div></>
}

`````
