# externals/plugin-astro/styles/format-nested-style-tag-content/input.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,55 +1,8 @@
 <html lang={content.lang || "en"}>
   <head>
     <MainHead title={content.title} />
-    <style lang="scss">
-      .hero {
-        padding: 8rem;
-        display: flex;
-        background-color: var(--text);
-        background-repeat: no-repeat;
-        background-size: cover;
-        min-height: 25vw;
-        color: white;
-        flex-direction: column;
-        align-items: center;
-        justify-content: center;
-      }
-      .tag {
-        margin-left: 0.5em;
-        margin-right: 0.5em;
-        text-transform: uppercase;
-        &:nth-of-type(1n) {
-          color: var(--c-green);
-        }
-        &:nth-of-type(2n) {
-          color: var(--c-orange);
-        }
-        &:nth-of-type(3n) {
-          color: var(--c-blue);
-        }
-        &:nth-of-type(4n) {
-          color: var(--c-pink);
-        }
-      }
-      .title {
-        font-size: var(--f-u10);
-        font-weight: 900;
-        text-transform: uppercase;
-        letter-spacing: 0.0625em;
-      }
-      .1eadIn {
-        color: var(--background);
-        background-color: var(--text);
-      }
-      .tagline {
-        font-weight: 300;
-        font-size: var(--f-u3);
-        line-height: 1.5;
-      }
-      .content {
-        font-size: var(--f-u1);
-        line-height: 2.2;
-      }
-    </style>
+    <style lang="scss"> 
+  .hero { padding: 8rem; display: flex; background-color: var(--text); background-repeat: no-repeat; background-size: cover; min-height: 25vw; color: white; flex-direction: column; align-items: center; justify-content: center; } .tag { margin-left: 0.5em; margin-right: 0.5em; text-transform: uppercase; &:nth-of-type(1n) { color: var(--c-green); } &:nth-of-type(2n) { color: var(--c-orange); } &:nth-of-type(3n) { color: var(--c-blue); } &:nth-of-type(4n) { color: var(--c-pink); } } .title { font-size: var(--f-u10); font-weight: 900; text-transform: uppercase; letter-spacing: 0.0625em; } .1eadIn { color: var(--background); background-color: var(--text); } .tagline { font-weight: 300; font-size: var(--f-u3); line-height: 1.5; } .content { font-size: var(--f-u1); line-height: 2.2; } 
+</style>
   </head>
 </html>

`````

### Actual (oxfmt)

`````astro
<html lang={content.lang || "en"}>
  <head>
    <MainHead title={content.title} />
    <style lang="scss"> 
  .hero { padding: 8rem; display: flex; background-color: var(--text); background-repeat: no-repeat; background-size: cover; min-height: 25vw; color: white; flex-direction: column; align-items: center; justify-content: center; } .tag { margin-left: 0.5em; margin-right: 0.5em; text-transform: uppercase; &:nth-of-type(1n) { color: var(--c-green); } &:nth-of-type(2n) { color: var(--c-orange); } &:nth-of-type(3n) { color: var(--c-blue); } &:nth-of-type(4n) { color: var(--c-pink); } } .title { font-size: var(--f-u10); font-weight: 900; text-transform: uppercase; letter-spacing: 0.0625em; } .1eadIn { color: var(--background); background-color: var(--text); } .tagline { font-weight: 300; font-size: var(--f-u3); line-height: 1.5; } .content { font-size: var(--f-u1); line-height: 2.2; } 
</style>
  </head>
</html>

`````

### Expected (prettier)

`````astro
<html lang={content.lang || "en"}>
  <head>
    <MainHead title={content.title} />
    <style lang="scss">
      .hero {
        padding: 8rem;
        display: flex;
        background-color: var(--text);
        background-repeat: no-repeat;
        background-size: cover;
        min-height: 25vw;
        color: white;
        flex-direction: column;
        align-items: center;
        justify-content: center;
      }
      .tag {
        margin-left: 0.5em;
        margin-right: 0.5em;
        text-transform: uppercase;
        &:nth-of-type(1n) {
          color: var(--c-green);
        }
        &:nth-of-type(2n) {
          color: var(--c-orange);
        }
        &:nth-of-type(3n) {
          color: var(--c-blue);
        }
        &:nth-of-type(4n) {
          color: var(--c-pink);
        }
      }
      .title {
        font-size: var(--f-u10);
        font-weight: 900;
        text-transform: uppercase;
        letter-spacing: 0.0625em;
      }
      .1eadIn {
        color: var(--background);
        background-color: var(--text);
      }
      .tagline {
        font-weight: 300;
        font-size: var(--f-u3);
        line-height: 1.5;
      }
      .content {
        font-size: var(--f-u1);
        line-height: 2.2;
      }
    </style>
  </head>
</html>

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
@@ -1,55 +1,8 @@
 <html lang={content.lang || 'en'}>
   <head>
     <MainHead title={content.title} />
-    <style lang="scss">
-      .hero {
-        padding: 8rem;
-        display: flex;
-        background-color: var(--text);
-        background-repeat: no-repeat;
-        background-size: cover;
-        min-height: 25vw;
-        color: white;
-        flex-direction: column;
-        align-items: center;
-        justify-content: center;
-      }
-      .tag {
-        margin-left: 0.5em;
-        margin-right: 0.5em;
-        text-transform: uppercase;
-        &:nth-of-type(1n) {
-          color: var(--c-green);
-        }
-        &:nth-of-type(2n) {
-          color: var(--c-orange);
-        }
-        &:nth-of-type(3n) {
-          color: var(--c-blue);
-        }
-        &:nth-of-type(4n) {
-          color: var(--c-pink);
-        }
-      }
-      .title {
-        font-size: var(--f-u10);
-        font-weight: 900;
-        text-transform: uppercase;
-        letter-spacing: 0.0625em;
-      }
-      .1eadIn {
-        color: var(--background);
-        background-color: var(--text);
-      }
-      .tagline {
-        font-weight: 300;
-        font-size: var(--f-u3);
-        line-height: 1.5;
-      }
-      .content {
-        font-size: var(--f-u1);
-        line-height: 2.2;
-      }
-    </style>
+    <style lang="scss"> 
+  .hero { padding: 8rem; display: flex; background-color: var(--text); background-repeat: no-repeat; background-size: cover; min-height: 25vw; color: white; flex-direction: column; align-items: center; justify-content: center; } .tag { margin-left: 0.5em; margin-right: 0.5em; text-transform: uppercase; &:nth-of-type(1n) { color: var(--c-green); } &:nth-of-type(2n) { color: var(--c-orange); } &:nth-of-type(3n) { color: var(--c-blue); } &:nth-of-type(4n) { color: var(--c-pink); } } .title { font-size: var(--f-u10); font-weight: 900; text-transform: uppercase; letter-spacing: 0.0625em; } .1eadIn { color: var(--background); background-color: var(--text); } .tagline { font-weight: 300; font-size: var(--f-u3); line-height: 1.5; } .content { font-size: var(--f-u1); line-height: 2.2; } 
+</style>
   </head>
 </html>

`````

### Actual (oxfmt)

`````astro
<html lang={content.lang || 'en'}>
  <head>
    <MainHead title={content.title} />
    <style lang="scss"> 
  .hero { padding: 8rem; display: flex; background-color: var(--text); background-repeat: no-repeat; background-size: cover; min-height: 25vw; color: white; flex-direction: column; align-items: center; justify-content: center; } .tag { margin-left: 0.5em; margin-right: 0.5em; text-transform: uppercase; &:nth-of-type(1n) { color: var(--c-green); } &:nth-of-type(2n) { color: var(--c-orange); } &:nth-of-type(3n) { color: var(--c-blue); } &:nth-of-type(4n) { color: var(--c-pink); } } .title { font-size: var(--f-u10); font-weight: 900; text-transform: uppercase; letter-spacing: 0.0625em; } .1eadIn { color: var(--background); background-color: var(--text); } .tagline { font-weight: 300; font-size: var(--f-u3); line-height: 1.5; } .content { font-size: var(--f-u1); line-height: 2.2; } 
</style>
  </head>
</html>

`````

### Expected (prettier)

`````astro
<html lang={content.lang || 'en'}>
  <head>
    <MainHead title={content.title} />
    <style lang="scss">
      .hero {
        padding: 8rem;
        display: flex;
        background-color: var(--text);
        background-repeat: no-repeat;
        background-size: cover;
        min-height: 25vw;
        color: white;
        flex-direction: column;
        align-items: center;
        justify-content: center;
      }
      .tag {
        margin-left: 0.5em;
        margin-right: 0.5em;
        text-transform: uppercase;
        &:nth-of-type(1n) {
          color: var(--c-green);
        }
        &:nth-of-type(2n) {
          color: var(--c-orange);
        }
        &:nth-of-type(3n) {
          color: var(--c-blue);
        }
        &:nth-of-type(4n) {
          color: var(--c-pink);
        }
      }
      .title {
        font-size: var(--f-u10);
        font-weight: 900;
        text-transform: uppercase;
        letter-spacing: 0.0625em;
      }
      .1eadIn {
        color: var(--background);
        background-color: var(--text);
      }
      .tagline {
        font-weight: 300;
        font-size: var(--f-u3);
        line-height: 1.5;
      }
      .content {
        font-size: var(--f-u1);
        line-height: 2.2;
      }
    </style>
  </head>
</html>

`````
