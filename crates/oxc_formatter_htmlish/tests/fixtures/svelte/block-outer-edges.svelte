<span>a</span>{#if c}<p>x</p>{/if}<span>b</span>

<span>a</span>{#if c}<p>x</p>{:else}<i>y</i>{/if}<span>b</span>

<span>a</span>{#if c}{:else}<p>x</p>{/if}<span>b</span>

<span>a</span>{#each items as item}<p>{item}</p>{/each}<span>b</span>

<span>a</span>{#await p}<p>loading</p>{:then v}<p>{v}</p>{/await}<span>b</span>

<span>a</span>{#await p then v}<p>{v}</p>{/await}<span>b</span>

<div><span>a</span>{#if c}<p>x</p>{/if}<span>b</span></div>

<div><span>a</span>{#if c}<i>x</i>{/if}{#each items as item}<p>{item}</p>{/each}<span>b</span></div>

<span>a</span>{#if c}<p>x</p>{:else}<div>y</div>{/if}<span>b</span>

<span>a</span>{#key k}<p>x</p>{/key}<span>b</span>

<span>a</span>{#each items as item}<p>{item}</p>{:else}<div>none</div>{/each}<span>b</span>

<span>a</span> {#if c}<p>x</p>{/if} <span>b</span>
<div><span>a</span>{#if c}<p>x</p>{:else if d}<p>y</p>{/if}<span>b</span></div>
<div><span>a</span>{#await p}<p>w</p>{:then v}<p>{v}</p>{:catch e}<p>{e}</p>{/await}<span>b</span></div>
<div><span>a</span>{#if c}{#if d}<p>x</p>{/if}{/if}<span>b</span></div>
<div><span>a</span>{#if c}{#snippet s()}<p>x</p>{/snippet}{/if}<span>b</span></div>
