<div bind:this={el} use:tooltip={{ text: 'hi',  placement: 'top' }} transition:fade|global={{ duration: 200 }} in:fly={{y:20}} out:fade animate:flip={{ duration: 300 }}></div>
<button on:click|preventDefault|stopPropagation={handle}>go</button>
<p style:color|important={color} style:--size="{size}px" class:active></p>
<input bind:value={() => value,   (v) => value = v.toLowerCase()} />
<div>
<!-- svelte-ignore a11y_click_events_have_key_events -->
<div onclick={() => {}}>x</div>
</div>
