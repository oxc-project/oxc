# Input

`````vue
<!-- The comment is alone on its line in the attribute, though nothing is before it in the expression -->
<template>
  <a
    :b="
      /* c */
      { state: aaaaaaaaaaaaaaaaaaaaa, diff: bbbbbbbbbbbbbbbbbbbbbbbb, more: ccccccccccccccccccc }
    "
    :d="x || /* c */
      y"
  />
</template>

`````

# Output

## `{"printWidth":80}`

`````vue
<!-- The comment is alone on its line in the attribute, though nothing is before it in the expression -->
<template>
  <a
    :b="
    /* c */
    {
      state: aaaaaaaaaaaaaaaaaaaaa,
      diff: bbbbbbbbbbbbbbbbbbbbbbbb,
      more: ccccccccccccccccccc,
    }"
    :d="x || /* c */ y"
  />
</template>

`````

## `{"printWidth":100,"vueIndentScriptAndStyle":true,"singleQuote":true,"semi":false}`

`````vue
<!-- The comment is alone on its line in the attribute, though nothing is before it in the expression -->
<template>
  <a
    :b="
    /* c */
    { state: aaaaaaaaaaaaaaaaaaaaa, diff: bbbbbbbbbbbbbbbbbbbbbbbb, more: ccccccccccccccccccc }"
    :d="x || /* c */ y"
  />
</template>

`````
