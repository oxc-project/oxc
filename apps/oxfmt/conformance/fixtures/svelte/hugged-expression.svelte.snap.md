# Input

`````svelte
<svelte:options preserveWhitespace />
<span class="class">{someVeryLongIdentifierName + anotherVeryLongIdentifierName + thirdVeryLongIdentifier}</span>
<span class="class">{someCondition ? someVeryLongIdentifierName : anotherVeryLongIdentifierNameThatGoesOn}</span>
<span class="class">{someObject.someVeryLongIdentifierName.anotherVeryLongIdentifierName.thirdIdentifier}</span>
<span class="class">{await someVeryLongIdentifierName.anotherVeryLongIdentifierName(argumentThatIsLong)}</span>
<span class="class">{someVeryLongIdentifierName + anotherVeryLongIdentifierName // comment
}</span>
<p>
  By continuing you agree to the <a href="https://www.example.com/privacy" target="_blank" class="cursor-pointer">{t("privacy.link")}</a>.
</p>
<span class="class">{(someVeryLongIdentifierName, anotherVeryLongIdentifierName, thirdIdentifierName)}</span>
<span class="class">{@html someVeryLongIdentifierName + anotherVeryLongIdentifierName + thirdIdentifier}</span>
<span class="class">{@render someVeryLongSnippetName(anotherVeryLongIdentifierName, thirdIdentifierName)}</span>
<span>{@html short}</span>
<b class="class">{(/a/.test(someVeryLongIdentifierName + anotherVeryLongIdentifierName + thirdIdentifier))}</b>
{#if a}{someVeryLongIdentifierName + anotherVeryLongIdentifierName + thirdVeryLongIdentifierName}{/if}

`````

# Output

## `{"svelte":{}}`

`````svelte
<svelte:options preserveWhitespace />

<span class="class">{
  someVeryLongIdentifierName + anotherVeryLongIdentifierName + thirdVeryLongIdentifier
}</span>
<span class="class">{
  someCondition ? someVeryLongIdentifierName : anotherVeryLongIdentifierNameThatGoesOn
}</span>
<span class="class">{
  someObject.someVeryLongIdentifierName.anotherVeryLongIdentifierName.thirdIdentifier
}</span>
<span class="class">{
  await someVeryLongIdentifierName.anotherVeryLongIdentifierName(argumentThatIsLong)
}</span>
<span class="class">{
  someVeryLongIdentifierName + anotherVeryLongIdentifierName // comment
}</span>
<p>
  By continuing you agree to the
  <a href="https://www.example.com/privacy" target="_blank" class="cursor-pointer">{
    t("privacy.link")
  }</a>.
</p>
<span class="class">{
  (someVeryLongIdentifierName, anotherVeryLongIdentifierName, thirdIdentifierName)
}</span>
<span class="class">{@html
  someVeryLongIdentifierName + anotherVeryLongIdentifierName + thirdIdentifier
}</span>
<span class="class">{@render
  someVeryLongSnippetName(anotherVeryLongIdentifierName, thirdIdentifierName)
}</span>
<span>{@html short}</span>
<b class="class">{
  (/a/).test(someVeryLongIdentifierName + anotherVeryLongIdentifierName + thirdIdentifier)
}</b>
{#if a}{someVeryLongIdentifierName +
    anotherVeryLongIdentifierName +
    thirdVeryLongIdentifierName}{/if}

`````
