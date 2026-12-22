# externals/appwrite-console/billing/alerts/newDevUpgradePro.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -22,9 +22,14 @@
     });
   }
 </script>
 
-{#if show && $organization?.$id && !$organization?.billingPlanDetails?.supportsCredits && !page.url.pathname.includes(base + "/account")}
+{#if
+  show &&
+  $organization?.$id &&
+  !$organization?.billingPlanDetails?.supportsCredits &&
+  !page.url.pathname.includes(base + "/account")
+}
   <GradientBanner on:close={handleClose}>
     <Layout.Stack
       gap="m"
       alignItems="center"

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { base } from "$app/paths";
  import { page } from "$app/state";
  import { Click, trackEvent } from "$lib/actions/analytics";
  import { NEW_DEV_PRO_UPGRADE_COUPON } from "$lib/constants";
  import { Button } from "$lib/elements/forms";
  import { organization } from "$lib/stores/organization";
  import { activeHeaderAlert } from "$routes/(console)/store";
  import GradientBanner from "../gradientBanner.svelte";
  import { isSmallViewport } from "$lib/stores/viewport";
  import { Layout, Typography } from "@appwrite.io/pink-svelte";

  let show = true;

  function handleClose() {
    show = false;
    const now = new Date().getTime();
    localStorage.setItem($activeHeaderAlert.id, now.toString());
    trackEvent("close_upgrade_banner", {
      source: "cloud_credits_banner",
      campaign: "WelcomeManual",
    });
  }
</script>

{#if
  show &&
  $organization?.$id &&
  !$organization?.billingPlanDetails?.supportsCredits &&
  !page.url.pathname.includes(base + "/account")
}
  <GradientBanner on:close={handleClose}>
    <Layout.Stack
      gap="m"
      alignItems="center"
      alignContent="center"
      direction={$isSmallViewport ? "column" : "row"}
    >
      <Typography.Text>Get $50 Cloud credits for Appwrite Pro.</Typography.Text>

      <Button
        secondary
        fullWidthMobile
        class="u-line-height-1"
        href={`${base}/apply-credit?code=${NEW_DEV_PRO_UPGRADE_COUPON}&org=${$organization.$id}`}
        on:click={() => {
          trackEvent(Click.CreditsRedeemClick, {
            from: "button",
            source: "cloud_credits_banner",
            campaign: "WelcomeManual",
          });
        }}
      >
        Claim credits
      </Button>
    </Layout.Stack>
  </GradientBanner>
{/if}

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { base } from "$app/paths";
  import { page } from "$app/state";
  import { Click, trackEvent } from "$lib/actions/analytics";
  import { NEW_DEV_PRO_UPGRADE_COUPON } from "$lib/constants";
  import { Button } from "$lib/elements/forms";
  import { organization } from "$lib/stores/organization";
  import { activeHeaderAlert } from "$routes/(console)/store";
  import GradientBanner from "../gradientBanner.svelte";
  import { isSmallViewport } from "$lib/stores/viewport";
  import { Layout, Typography } from "@appwrite.io/pink-svelte";

  let show = true;

  function handleClose() {
    show = false;
    const now = new Date().getTime();
    localStorage.setItem($activeHeaderAlert.id, now.toString());
    trackEvent("close_upgrade_banner", {
      source: "cloud_credits_banner",
      campaign: "WelcomeManual",
    });
  }
</script>

{#if show && $organization?.$id && !$organization?.billingPlanDetails?.supportsCredits && !page.url.pathname.includes(base + "/account")}
  <GradientBanner on:close={handleClose}>
    <Layout.Stack
      gap="m"
      alignItems="center"
      alignContent="center"
      direction={$isSmallViewport ? "column" : "row"}
    >
      <Typography.Text>Get $50 Cloud credits for Appwrite Pro.</Typography.Text>

      <Button
        secondary
        fullWidthMobile
        class="u-line-height-1"
        href={`${base}/apply-credit?code=${NEW_DEV_PRO_UPGRADE_COUPON}&org=${$organization.$id}`}
        on:click={() => {
          trackEvent(Click.CreditsRedeemClick, {
            from: "button",
            source: "cloud_credits_banner",
            campaign: "WelcomeManual",
          });
        }}
      >
        Claim credits
      </Button>
    </Layout.Stack>
  </GradientBanner>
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
@@ -22,9 +22,14 @@
     });
   }
 </script>
 
-{#if show && $organization?.$id && !$organization?.billingPlanDetails?.supportsCredits && !page.url.pathname.includes(base + '/account')}
+{#if
+  show &&
+  $organization?.$id &&
+  !$organization?.billingPlanDetails?.supportsCredits &&
+  !page.url.pathname.includes(base + '/account')
+}
   <GradientBanner on:close={handleClose}>
     <Layout.Stack gap="m" alignItems="center" alignContent="center" direction={$isSmallViewport ? 'column' : 'row'}>
       <Typography.Text>Get $50 Cloud credits for Appwrite Pro.</Typography.Text>
 

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { base } from '$app/paths';
  import { page } from '$app/state';
  import { Click, trackEvent } from '$lib/actions/analytics';
  import { NEW_DEV_PRO_UPGRADE_COUPON } from '$lib/constants';
  import { Button } from '$lib/elements/forms';
  import { organization } from '$lib/stores/organization';
  import { activeHeaderAlert } from '$routes/(console)/store';
  import GradientBanner from '../gradientBanner.svelte';
  import { isSmallViewport } from '$lib/stores/viewport';
  import { Layout, Typography } from '@appwrite.io/pink-svelte';

  let show = true;

  function handleClose() {
    show = false;
    const now = new Date().getTime();
    localStorage.setItem($activeHeaderAlert.id, now.toString());
    trackEvent('close_upgrade_banner', {
      source: 'cloud_credits_banner',
      campaign: 'WelcomeManual',
    });
  }
</script>

{#if
  show &&
  $organization?.$id &&
  !$organization?.billingPlanDetails?.supportsCredits &&
  !page.url.pathname.includes(base + '/account')
}
  <GradientBanner on:close={handleClose}>
    <Layout.Stack gap="m" alignItems="center" alignContent="center" direction={$isSmallViewport ? 'column' : 'row'}>
      <Typography.Text>Get $50 Cloud credits for Appwrite Pro.</Typography.Text>

      <Button
        secondary
        fullWidthMobile
        class="u-line-height-1"
        href={`${base}/apply-credit?code=${NEW_DEV_PRO_UPGRADE_COUPON}&org=${$organization.$id}`}
        on:click={() => {
          trackEvent(Click.CreditsRedeemClick, {
            from: 'button',
            source: 'cloud_credits_banner',
            campaign: 'WelcomeManual',
          });
        }}>
        Claim credits
      </Button>
    </Layout.Stack>
  </GradientBanner>
{/if}

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { base } from '$app/paths';
  import { page } from '$app/state';
  import { Click, trackEvent } from '$lib/actions/analytics';
  import { NEW_DEV_PRO_UPGRADE_COUPON } from '$lib/constants';
  import { Button } from '$lib/elements/forms';
  import { organization } from '$lib/stores/organization';
  import { activeHeaderAlert } from '$routes/(console)/store';
  import GradientBanner from '../gradientBanner.svelte';
  import { isSmallViewport } from '$lib/stores/viewport';
  import { Layout, Typography } from '@appwrite.io/pink-svelte';

  let show = true;

  function handleClose() {
    show = false;
    const now = new Date().getTime();
    localStorage.setItem($activeHeaderAlert.id, now.toString());
    trackEvent('close_upgrade_banner', {
      source: 'cloud_credits_banner',
      campaign: 'WelcomeManual',
    });
  }
</script>

{#if show && $organization?.$id && !$organization?.billingPlanDetails?.supportsCredits && !page.url.pathname.includes(base + '/account')}
  <GradientBanner on:close={handleClose}>
    <Layout.Stack gap="m" alignItems="center" alignContent="center" direction={$isSmallViewport ? 'column' : 'row'}>
      <Typography.Text>Get $50 Cloud credits for Appwrite Pro.</Typography.Text>

      <Button
        secondary
        fullWidthMobile
        class="u-line-height-1"
        href={`${base}/apply-credit?code=${NEW_DEV_PRO_UPGRADE_COUPON}&org=${$organization.$id}`}
        on:click={() => {
          trackEvent(Click.CreditsRedeemClick, {
            from: 'button',
            source: 'cloud_credits_banner',
            campaign: 'WelcomeManual',
          });
        }}>
        Claim credits
      </Button>
    </Layout.Stack>
  </GradientBanner>
{/if}

`````
