# externals/appwrite-console/billing/couponInput.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -58,11 +58,9 @@
 </Layout.Stack>
 {#if couponData?.status === "error"}
   <div>
     <span class="icon-exclamation-circle u-color-text-danger"></span>
-    <span>
-      {couponData.code.toUpperCase()} is not a valid promo code
-    </span>
+    <span>{couponData.code.toUpperCase()} is not a valid promo code</span>
   </div>
 {:else if couponData?.status === "active"}
   <div class="u-flex u-main-space-between u-cross-center">
     <div>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { sdk } from "$lib/stores/sdk";
  import { createEventDispatcher } from "svelte";
  import { Layout } from "@appwrite.io/pink-svelte";
  import type { Models } from "@appwrite.io/console";
  import { formatCurrency } from "$lib/helpers/numbers";
  import { Button, InputText } from "$lib/elements/forms";

  const dispatch = createEventDispatcher();

  export let required = false;
  export let coupon: string = "";
  export let couponData: Partial<Models.Coupon> = {
    code: null,
    status: null,
    credits: null,
  };

  async function addCoupon() {
    try {
      couponData = await sdk.forConsole.account.getCoupon({
        couponId: coupon,
      });

      dispatch("validation", couponData);
      coupon = null;
    } catch (error) {
      couponData.code = coupon;
      couponData.status = "error";
    }
  }

  function removeCoupon() {
    couponData = {
      code: null,
      status: null,
      credits: null,
    };
  }
</script>

<Layout.Stack direction="row" gap="s" wrap="wrap" alignItems="center">
  <InputText
    placeholder="Coupon code"
    id="code"
    label="Add credits"
    {required}
    disabled={couponData?.status === "active"}
    bind:value={coupon}
  ></InputText>
  <Button
    secondary
    disabled={couponData?.status === "active" || !coupon}
    on:click={addCoupon}
  >
    Apply
  </Button>
</Layout.Stack>
{#if couponData?.status === "error"}
  <div>
    <span class="icon-exclamation-circle u-color-text-danger"></span>
    <span>{couponData.code.toUpperCase()} is not a valid promo code</span>
  </div>
{:else if couponData?.status === "active"}
  <div class="u-flex u-main-space-between u-cross-center">
    <div>
      <span class="icon-tag u-color-text-success"></span>
      <slot data={couponData}>
        <span>
          {couponData.code.toUpperCase()} applied (-{formatCurrency(
            couponData.credits,
          )})
        </span>
      </slot>
    </div>
    <Button icon text on:click={removeCoupon}>
      <span class="icon-x"></span>
    </Button>
  </div>
{/if}

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { sdk } from "$lib/stores/sdk";
  import { createEventDispatcher } from "svelte";
  import { Layout } from "@appwrite.io/pink-svelte";
  import type { Models } from "@appwrite.io/console";
  import { formatCurrency } from "$lib/helpers/numbers";
  import { Button, InputText } from "$lib/elements/forms";

  const dispatch = createEventDispatcher();

  export let required = false;
  export let coupon: string = "";
  export let couponData: Partial<Models.Coupon> = {
    code: null,
    status: null,
    credits: null,
  };

  async function addCoupon() {
    try {
      couponData = await sdk.forConsole.account.getCoupon({
        couponId: coupon,
      });

      dispatch("validation", couponData);
      coupon = null;
    } catch (error) {
      couponData.code = coupon;
      couponData.status = "error";
    }
  }

  function removeCoupon() {
    couponData = {
      code: null,
      status: null,
      credits: null,
    };
  }
</script>

<Layout.Stack direction="row" gap="s" wrap="wrap" alignItems="center">
  <InputText
    placeholder="Coupon code"
    id="code"
    label="Add credits"
    {required}
    disabled={couponData?.status === "active"}
    bind:value={coupon}
  ></InputText>
  <Button
    secondary
    disabled={couponData?.status === "active" || !coupon}
    on:click={addCoupon}
  >
    Apply
  </Button>
</Layout.Stack>
{#if couponData?.status === "error"}
  <div>
    <span class="icon-exclamation-circle u-color-text-danger"></span>
    <span>
      {couponData.code.toUpperCase()} is not a valid promo code
    </span>
  </div>
{:else if couponData?.status === "active"}
  <div class="u-flex u-main-space-between u-cross-center">
    <div>
      <span class="icon-tag u-color-text-success"></span>
      <slot data={couponData}>
        <span>
          {couponData.code.toUpperCase()} applied (-{formatCurrency(
            couponData.credits,
          )})
        </span>
      </slot>
    </div>
    <Button icon text on:click={removeCoupon}>
      <span class="icon-x"></span>
    </Button>
  </div>
{/if}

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
@@ -45,27 +45,22 @@
     id="code"
     label="Add credits"
     {required}
     disabled={couponData?.status === 'active'}
-    bind:value={coupon}>
-  </InputText>
+    bind:value={coupon}></InputText>
   <Button secondary disabled={couponData?.status === 'active' || !coupon} on:click={addCoupon}>Apply</Button>
 </Layout.Stack>
 {#if couponData?.status === 'error'}
   <div>
     <span class="icon-exclamation-circle u-color-text-danger"></span>
-    <span>
-      {couponData.code.toUpperCase()} is not a valid promo code
-    </span>
+    <span>{couponData.code.toUpperCase()} is not a valid promo code</span>
   </div>
 {:else if couponData?.status === 'active'}
   <div class="u-flex u-main-space-between u-cross-center">
     <div>
       <span class="icon-tag u-color-text-success"></span>
       <slot data={couponData}>
-        <span>
-          {couponData.code.toUpperCase()} applied (-{formatCurrency(couponData.credits)})
-        </span>
+        <span>{couponData.code.toUpperCase()} applied (-{formatCurrency(couponData.credits)})</span>
       </slot>
     </div>
     <Button icon text on:click={removeCoupon}><span class="icon-x"></span></Button>
   </div>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { sdk } from '$lib/stores/sdk';
  import { createEventDispatcher } from 'svelte';
  import { Layout } from '@appwrite.io/pink-svelte';
  import type { Models } from '@appwrite.io/console';
  import { formatCurrency } from '$lib/helpers/numbers';
  import { Button, InputText } from '$lib/elements/forms';

  const dispatch = createEventDispatcher();

  export let required = false;
  export let coupon: string = '';
  export let couponData: Partial<Models.Coupon> = {
    code: null,
    status: null,
    credits: null,
  };

  async function addCoupon() {
    try {
      couponData = await sdk.forConsole.account.getCoupon({
        couponId: coupon,
      });

      dispatch('validation', couponData);
      coupon = null;
    } catch (error) {
      couponData.code = coupon;
      couponData.status = 'error';
    }
  }

  function removeCoupon() {
    couponData = {
      code: null,
      status: null,
      credits: null,
    };
  }
</script>

<Layout.Stack direction="row" gap="s" wrap="wrap" alignItems="center">
  <InputText
    placeholder="Coupon code"
    id="code"
    label="Add credits"
    {required}
    disabled={couponData?.status === 'active'}
    bind:value={coupon}></InputText>
  <Button secondary disabled={couponData?.status === 'active' || !coupon} on:click={addCoupon}>Apply</Button>
</Layout.Stack>
{#if couponData?.status === 'error'}
  <div>
    <span class="icon-exclamation-circle u-color-text-danger"></span>
    <span>{couponData.code.toUpperCase()} is not a valid promo code</span>
  </div>
{:else if couponData?.status === 'active'}
  <div class="u-flex u-main-space-between u-cross-center">
    <div>
      <span class="icon-tag u-color-text-success"></span>
      <slot data={couponData}>
        <span>{couponData.code.toUpperCase()} applied (-{formatCurrency(couponData.credits)})</span>
      </slot>
    </div>
    <Button icon text on:click={removeCoupon}><span class="icon-x"></span></Button>
  </div>
{/if}

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { sdk } from '$lib/stores/sdk';
  import { createEventDispatcher } from 'svelte';
  import { Layout } from '@appwrite.io/pink-svelte';
  import type { Models } from '@appwrite.io/console';
  import { formatCurrency } from '$lib/helpers/numbers';
  import { Button, InputText } from '$lib/elements/forms';

  const dispatch = createEventDispatcher();

  export let required = false;
  export let coupon: string = '';
  export let couponData: Partial<Models.Coupon> = {
    code: null,
    status: null,
    credits: null,
  };

  async function addCoupon() {
    try {
      couponData = await sdk.forConsole.account.getCoupon({
        couponId: coupon,
      });

      dispatch('validation', couponData);
      coupon = null;
    } catch (error) {
      couponData.code = coupon;
      couponData.status = 'error';
    }
  }

  function removeCoupon() {
    couponData = {
      code: null,
      status: null,
      credits: null,
    };
  }
</script>

<Layout.Stack direction="row" gap="s" wrap="wrap" alignItems="center">
  <InputText
    placeholder="Coupon code"
    id="code"
    label="Add credits"
    {required}
    disabled={couponData?.status === 'active'}
    bind:value={coupon}>
  </InputText>
  <Button secondary disabled={couponData?.status === 'active' || !coupon} on:click={addCoupon}>Apply</Button>
</Layout.Stack>
{#if couponData?.status === 'error'}
  <div>
    <span class="icon-exclamation-circle u-color-text-danger"></span>
    <span>
      {couponData.code.toUpperCase()} is not a valid promo code
    </span>
  </div>
{:else if couponData?.status === 'active'}
  <div class="u-flex u-main-space-between u-cross-center">
    <div>
      <span class="icon-tag u-color-text-success"></span>
      <slot data={couponData}>
        <span>
          {couponData.code.toUpperCase()} applied (-{formatCurrency(couponData.credits)})
        </span>
      </slot>
    </div>
    <Button icon text on:click={removeCoupon}><span class="icon-x"></span></Button>
  </div>
{/if}

`````
