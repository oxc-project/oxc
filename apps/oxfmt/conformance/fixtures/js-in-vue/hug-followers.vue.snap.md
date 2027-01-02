# Input

`````vue
<template>
  <p>
    By continuing you agree to the <a href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">{{ privacyLink }}</a>.
  </p>
  <p>
    See <a href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">{{ privacyLink }}</a>{{ more }} here.
  </p>
  <p>
    See <a href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">{{ privacyLink }}</a><b>bold</b> here.
  </p>
  <p>
    See <a href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">{{ privacyLink }}</a><!--
    c --> here.
  </p>
  <p>
    Your preferred language: <strong>{{ languageCtrl.value | json }}</strong>&nbsp;
    <button>Reset</button>
  </p>
  <ul><a>{{ c }}</a><em>{{ a }}</em>, x</ul>
  <p>See <b>{{ someVeryLongIdentifierName + anotherVeryLongIdentifierName + thirdIdentifier }}</b><i>x</i> WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW more</p>
</template>

`````

# Output

## `{"printWidth":80}`

`````vue
<template>
  <p>
    By continuing you agree to the
    <a
      href="https://www.comfy.org/privacy"
      target="_blank"
      class="cursor-pointer"
      >{{ privacyLink }}</a>.
  </p>
  <p>
    See
    <a
      href="https://www.comfy.org/privacy"
      target="_blank"
      class="cursor-pointer"
      >{{ privacyLink }}</a>{{ more }} here.
  </p>
  <p>
    See
    <a
      href="https://www.comfy.org/privacy"
      target="_blank"
      class="cursor-pointer"
      >{{ privacyLink }}</a><b>bold</b> here.
  </p>
  <p>
    See
    <a
      href="https://www.comfy.org/privacy"
      target="_blank"
      class="cursor-pointer"
      >{{ privacyLink }}</a><!--
    c -->
    here.
  </p>
  <p>
    Your preferred language:
    <strong>{{ languageCtrl.value | json }}</strong>&nbsp;
    <button>Reset</button>
  </p>
  <ul>
    <a>{{ c }}</a
    ><em>{{ a }}</em
    >, x
  </ul>
  <p>
    See
    <b>{{
      someVeryLongIdentifierName +
      anotherVeryLongIdentifierName +
      thirdIdentifier
    }}</b><i>x</i>
    WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW
    more
  </p>
</template>

`````

## `{"printWidth":100,"vueIndentScriptAndStyle":true,"singleQuote":true,"semi":false}`

`````vue
<template>
  <p>
    By continuing you agree to the
    <a href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">{{
      privacyLink
    }}</a>.
  </p>
  <p>
    See
    <a href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">{{
      privacyLink
    }}</a>{{ more }} here.
  </p>
  <p>
    See
    <a href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">{{
      privacyLink
    }}</a><b>bold</b> here.
  </p>
  <p>
    See
    <a href="https://www.comfy.org/privacy" target="_blank" class="cursor-pointer">{{
      privacyLink
    }}</a><!--
    c -->
    here.
  </p>
  <p>
    Your preferred language: <strong>{{ languageCtrl.value | json }}</strong>&nbsp;
    <button>Reset</button>
  </p>
  <ul>
    <a>{{ c }}</a
    ><em>{{ a }}</em
    >, x
  </ul>
  <p>
    See <b>{{ someVeryLongIdentifierName + anotherVeryLongIdentifierName + thirdIdentifier }}</b
    ><i>x</i> WWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWWW more
  </p>
</template>

`````
