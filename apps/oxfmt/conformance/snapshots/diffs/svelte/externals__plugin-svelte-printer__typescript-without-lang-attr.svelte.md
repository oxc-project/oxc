# externals/plugin-svelte-printer/typescript-without-lang-attr.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -1,23 +1,23 @@
 <script>
-  interface A {
-    b: string;
-  }
-  type Foo<T> = T extends true ? A & { b: boolean } : string;
-  type SeussFish = `${Quantity | Color} fish`;
-  const a: A = { b: "" };
+    interface A {
+        b: string;
+    }
+    type Foo<T> = T extends true ? A & { b: boolean } : string;
+    type SeussFish = `${Quantity | Color} fish`;
+    const a: A = { b: "" };
 
-  function foo(a: A): void {
-    const foo = <Foo<true>>a;
-    return null as any;
-  }
+    function foo(a: A): void {
+        const foo = <Foo<true>>a;
+        return null as any;
+    }
 
-  const bar: () => void = () => {};
+    const bar: () => void = () => {};
 
-  abstract class B<T> {
-    t: T;
-  }
+    abstract class B<T> {
+        t: T;
+    }
 
-  enum E {
-    a = 1,
-  }
+    enum E {
+        a = 1,
+    }
 </script>

`````

### Actual (oxfmt)

`````svelte
<script>
    interface A {
        b: string;
    }
    type Foo<T> = T extends true ? A & { b: boolean } : string;
    type SeussFish = `${Quantity | Color} fish`;
    const a: A = { b: "" };

    function foo(a: A): void {
        const foo = <Foo<true>>a;
        return null as any;
    }

    const bar: () => void = () => {};

    abstract class B<T> {
        t: T;
    }

    enum E {
        a = 1,
    }
</script>

`````

### Expected (prettier)

`````svelte
<script>
  interface A {
    b: string;
  }
  type Foo<T> = T extends true ? A & { b: boolean } : string;
  type SeussFish = `${Quantity | Color} fish`;
  const a: A = { b: "" };

  function foo(a: A): void {
    const foo = <Foo<true>>a;
    return null as any;
  }

  const bar: () => void = () => {};

  abstract class B<T> {
    t: T;
  }

  enum E {
    a = 1,
  }
</script>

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
@@ -1,23 +1,23 @@
 <script>
-  interface A {
-    b: string;
-  }
-  type Foo<T> = T extends true ? A & { b: boolean } : string;
-  type SeussFish = `${Quantity | Color} fish`;
-  const a: A = { b: '' };
+    interface A {
+        b: string;
+    }
+    type Foo<T> = T extends true ? A & { b: boolean } : string;
+    type SeussFish = `${Quantity | Color} fish`;
+    const a: A = { b: "" };
 
-  function foo(a: A): void {
-    const foo = <Foo<true>>a;
-    return null as any;
-  }
+    function foo(a: A): void {
+        const foo = <Foo<true>>a;
+        return null as any;
+    }
 
-  const bar: () => void = () => {};
+    const bar: () => void = () => {};
 
-  abstract class B<T> {
-    t: T;
-  }
+    abstract class B<T> {
+        t: T;
+    }
 
-  enum E {
-    a = 1,
-  }
+    enum E {
+        a = 1,
+    }
 </script>

`````

### Actual (oxfmt)

`````svelte
<script>
    interface A {
        b: string;
    }
    type Foo<T> = T extends true ? A & { b: boolean } : string;
    type SeussFish = `${Quantity | Color} fish`;
    const a: A = { b: "" };

    function foo(a: A): void {
        const foo = <Foo<true>>a;
        return null as any;
    }

    const bar: () => void = () => {};

    abstract class B<T> {
        t: T;
    }

    enum E {
        a = 1,
    }
</script>

`````

### Expected (prettier)

`````svelte
<script>
  interface A {
    b: string;
  }
  type Foo<T> = T extends true ? A & { b: boolean } : string;
  type SeussFish = `${Quantity | Color} fish`;
  const a: A = { b: '' };

  function foo(a: A): void {
    const foo = <Foo<true>>a;
    return null as any;
  }

  const bar: () => void = () => {};

  abstract class B<T> {
    t: T;
  }

  enum E {
    a = 1,
  }
</script>

`````
