<Tooltip.Content class="bg-black text-white" arrowClasses="bg-black">Copy code to the clipboard</Tooltip.Content>
<span>{#if a}x{/if}</span>
<p>To view logs and errors, enable them in your <a href="https://example.com/some/very/long/path/to/settings">site settings</a>.</p>
<p><i class="some-icon-class another-class"></i>text that is long enough to need breaking somewhere</p>
<p><span>{#if b}{/if}some text long enough to need a break somewhere along the line here</span></p>
<p><span><link rel="x" />some text long enough to need a break somewhere along the line here</span></p>
<pre><b>x</b><i> y </i></pre>
<textarea> x </textarea>
{#if error?.message}
  <li>{error.message}</li>
{/if}
<div>{#if loading}<Spinner />{:else}<p><b>nested</b></p>{/if}</div>
<span> </span>
<b>x</b>{#if a}{/if}
<Comp />{#each xs as x}
{/each}
