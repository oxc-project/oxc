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
