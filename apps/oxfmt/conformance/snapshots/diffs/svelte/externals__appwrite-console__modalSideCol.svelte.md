# externals/appwrite-console/modalSideCol.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -29,9 +29,10 @@
             title="Close Modal"
             on:click={() =>
               trackEvent(Click.ModalCloseClick, {
                 from: "button",
-              })}
+              })
+            }
             on:click={close}
           >
             <span class="icon-x" aria-hidden="true"></span>
           </button>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { ModalWrapper } from "$lib/components";
  import { Click, trackEvent } from "$lib/actions/analytics";

  export let show = false;
  export let title = "";
  export let description = "";
  export let style = "";
</script>

<ModalWrapper bind:show let:close {style}>
  <div class="grid-1-1 u-width-full-line mk-grid">
    <div class="mk-grid-item-1 u-width-full-line is-not-mobile">
      <slot name="side" />
    </div>
    <div class="u-padding-32 mk-grid-item-2">
      <header class="modal-header">
        <div class="u-flex u-main-space-between u-gap-16">
          <h4 class="modal-title heading-level-5">
            <slot name="title">
              {title}
            </slot>
          </h4>
          <button
            type="button"
            class="button is-text is-only-icon"
            style="--button-size:1.5rem;"
            aria-label="Close Modal"
            title="Close Modal"
            on:click={() =>
              trackEvent(Click.ModalCloseClick, {
                from: "button",
              })
            }
            on:click={close}
          >
            <span class="icon-x" aria-hidden="true"></span>
          </button>
        </div>
        <p class="u-margin-block-start-4">
          <slot name="description">
            {description}
          </slot>
        </p>
      </header>
      <div class="modal-content">
        <div
          class="modal-content-spacer u-flex-vertical u-gap-24 u-width-full-line"
        >
          <slot />
        </div>
      </div>
    </div>
  </div>
</ModalWrapper>

<style lang="scss">
  @use "@appwrite.io/pink-legacy/src/abstract/mixins/scroll";

  .mk-grid {
    overflow: hidden;
    &-item-1 {
      overflow: hidden;
    }
    &-item-2 {
      overflow: auto;
      @include scroll.scroll;
    }
  }

  @media screen and (max-width: 768px) {
    .mk-grid {
      &-item-1 {
        order: 2;
        max-height: 16rem;
      }

      &-item-2 {
        order: 1;
      }
    }
  }
</style>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { ModalWrapper } from "$lib/components";
  import { Click, trackEvent } from "$lib/actions/analytics";

  export let show = false;
  export let title = "";
  export let description = "";
  export let style = "";
</script>

<ModalWrapper bind:show let:close {style}>
  <div class="grid-1-1 u-width-full-line mk-grid">
    <div class="mk-grid-item-1 u-width-full-line is-not-mobile">
      <slot name="side" />
    </div>
    <div class="u-padding-32 mk-grid-item-2">
      <header class="modal-header">
        <div class="u-flex u-main-space-between u-gap-16">
          <h4 class="modal-title heading-level-5">
            <slot name="title">
              {title}
            </slot>
          </h4>
          <button
            type="button"
            class="button is-text is-only-icon"
            style="--button-size:1.5rem;"
            aria-label="Close Modal"
            title="Close Modal"
            on:click={() =>
              trackEvent(Click.ModalCloseClick, {
                from: "button",
              })}
            on:click={close}
          >
            <span class="icon-x" aria-hidden="true"></span>
          </button>
        </div>
        <p class="u-margin-block-start-4">
          <slot name="description">
            {description}
          </slot>
        </p>
      </header>
      <div class="modal-content">
        <div
          class="modal-content-spacer u-flex-vertical u-gap-24 u-width-full-line"
        >
          <slot />
        </div>
      </div>
    </div>
  </div>
</ModalWrapper>

<style lang="scss">
  @use "@appwrite.io/pink-legacy/src/abstract/mixins/scroll";

  .mk-grid {
    overflow: hidden;
    &-item-1 {
      overflow: hidden;
    }
    &-item-2 {
      overflow: auto;
      @include scroll.scroll;
    }
  }

  @media screen and (max-width: 768px) {
    .mk-grid {
      &-item-1 {
        order: 2;
        max-height: 16rem;
      }

      &-item-2 {
        order: 1;
      }
    }
  }
</style>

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
@@ -57,9 +57,10 @@
             title="Close Modal"
             on:click={() =>
               trackEvent(Click.ModalCloseClick, {
                 from: 'button',
-              })}
+              })
+            }
             on:click={close}>
             <span class="icon-x" aria-hidden="true"></span>
           </button>
         </div>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { ModalWrapper } from '$lib/components';
  import { Click, trackEvent } from '$lib/actions/analytics';

  export let show = false;
  export let title = '';
  export let description = '';
  export let style = '';
</script>

<style lang="scss">
  @use '@appwrite.io/pink-legacy/src/abstract/mixins/scroll';

  .mk-grid {
    overflow: hidden;
    &-item-1 {
      overflow: hidden;
    }
    &-item-2 {
      overflow: auto;
      @include scroll.scroll;
    }
  }

  @media screen and (max-width: 768px) {
    .mk-grid {
      &-item-1 {
        order: 2;
        max-height: 16rem;
      }

      &-item-2 {
        order: 1;
      }
    }
  }
</style>

<ModalWrapper bind:show let:close {style}>
  <div class="grid-1-1 u-width-full-line mk-grid">
    <div class="mk-grid-item-1 u-width-full-line is-not-mobile">
      <slot name="side" />
    </div>
    <div class="u-padding-32 mk-grid-item-2">
      <header class="modal-header">
        <div class="u-flex u-main-space-between u-gap-16">
          <h4 class="modal-title heading-level-5">
            <slot name="title">
              {title}
            </slot>
          </h4>
          <button
            type="button"
            class="button is-text is-only-icon"
            style="--button-size:1.5rem;"
            aria-label="Close Modal"
            title="Close Modal"
            on:click={() =>
              trackEvent(Click.ModalCloseClick, {
                from: 'button',
              })
            }
            on:click={close}>
            <span class="icon-x" aria-hidden="true"></span>
          </button>
        </div>
        <p class="u-margin-block-start-4">
          <slot name="description">
            {description}
          </slot>
        </p>
      </header>
      <div class="modal-content">
        <div class="modal-content-spacer u-flex-vertical u-gap-24 u-width-full-line">
          <slot />
        </div>
      </div>
    </div>
  </div>
</ModalWrapper>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { ModalWrapper } from '$lib/components';
  import { Click, trackEvent } from '$lib/actions/analytics';

  export let show = false;
  export let title = '';
  export let description = '';
  export let style = '';
</script>

<style lang="scss">
  @use '@appwrite.io/pink-legacy/src/abstract/mixins/scroll';

  .mk-grid {
    overflow: hidden;
    &-item-1 {
      overflow: hidden;
    }
    &-item-2 {
      overflow: auto;
      @include scroll.scroll;
    }
  }

  @media screen and (max-width: 768px) {
    .mk-grid {
      &-item-1 {
        order: 2;
        max-height: 16rem;
      }

      &-item-2 {
        order: 1;
      }
    }
  }
</style>

<ModalWrapper bind:show let:close {style}>
  <div class="grid-1-1 u-width-full-line mk-grid">
    <div class="mk-grid-item-1 u-width-full-line is-not-mobile">
      <slot name="side" />
    </div>
    <div class="u-padding-32 mk-grid-item-2">
      <header class="modal-header">
        <div class="u-flex u-main-space-between u-gap-16">
          <h4 class="modal-title heading-level-5">
            <slot name="title">
              {title}
            </slot>
          </h4>
          <button
            type="button"
            class="button is-text is-only-icon"
            style="--button-size:1.5rem;"
            aria-label="Close Modal"
            title="Close Modal"
            on:click={() =>
              trackEvent(Click.ModalCloseClick, {
                from: 'button',
              })}
            on:click={close}>
            <span class="icon-x" aria-hidden="true"></span>
          </button>
        </div>
        <p class="u-margin-block-start-4">
          <slot name="description">
            {description}
          </slot>
        </p>
      </header>
      <div class="modal-content">
        <div class="modal-content-spacer u-flex-vertical u-gap-24 u-width-full-line">
          <slot />
        </div>
      </div>
    </div>
  </div>
</ModalWrapper>

`````
