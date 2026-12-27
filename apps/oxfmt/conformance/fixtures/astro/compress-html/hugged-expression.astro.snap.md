# Input

`````astro
<span class="class">{someVeryLongIdentifierName + anotherVeryLongIdentifierName + third}</span>
<span class="class">{someCondition ? someVeryLongIdentifierName : anotherVeryLongIdentifierName}</span>
<span class="class">{someObject.someVeryLongIdentifierName.anotherVeryLongIdentifierName.x}</span>
<span class="class">{await someVeryLongIdentifierName.anotherVeryLongIdentifierName(argument)}</span>
<span class="class">{items.map((item) => <b class="bold">{item.someVeryLongIdentifierName}</b>)}</span>
<span class="class">{someVeryLongIdentifierName + anotherVeryLongIdentifierName // comment
}</span>
<p>
  By continuing you agree to the <a href="https://www.comfy.org/privacy" target="_blank" class="cursor">{t("privacy.link")}</a>.
</p>
<button class="class">{someVeryLongIdentifierName + anotherVeryLongIdentifierName + third}</button>
<span class="class">{(someVeryLongIdentifierName, anotherVeryLongIdentifierName, thirdIdentifier)}</span>
<span>{<b class="x">bold</b> && someVeryLongIdentifierName + anotherVeryLongIdentifierName + third}</span>
<p>text <b>{/* a very long comment that keeps going on and on and on and on */}</b>, and</p>

`````

# Output

## `{"printWidth":80,"astro":{"compressHTML":"html"}}`

`````astro
<span class="class">{
  someVeryLongIdentifierName + anotherVeryLongIdentifierName + third
}</span>
<span class="class">{
  someCondition ? someVeryLongIdentifierName : anotherVeryLongIdentifierName
}</span>
<span class="class">{
  someObject.someVeryLongIdentifierName.anotherVeryLongIdentifierName.x
}</span>
<span class="class">{
  await someVeryLongIdentifierName.anotherVeryLongIdentifierName(argument)
}</span>
<span class="class">{
  items.map((item) => <b class="bold">{item.someVeryLongIdentifierName}</b>)
}</span>
<span class="class">{
  someVeryLongIdentifierName + anotherVeryLongIdentifierName // comment
}</span>
<p>
  By continuing you agree to the
  <a href="https://www.comfy.org/privacy" target="_blank" class="cursor">{
    t("privacy.link")
  }</a>.
</p>
<button class="class">
  {someVeryLongIdentifierName + anotherVeryLongIdentifierName + third}
</button>
<span class="class">{
  (someVeryLongIdentifierName, anotherVeryLongIdentifierName, thirdIdentifier)
}</span>
<span>{
  <b class="x">bold</b> && someVeryLongIdentifierName +
  anotherVeryLongIdentifierName + third}</span>
<p>
  text
  <b>{/* a very long comment that keeps going on and on and on and on */}</b>,
  and
</p>

`````
