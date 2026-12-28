# externals/appwrite-console/support.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -168,10 +168,9 @@
           width="250"
           height="30"
           frameborder="0"
           scrolling="no"
-        >
-        </iframe>
+        ></iframe>
       {/key}
     </div>
   {/if}
 </section>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { Button } from "$lib/elements/forms";
  import { wizard } from "$lib/stores/wizard";
  import SupportWizard from "$routes/(console)/supportWizard.svelte";
  import {
    isSupportOnline,
    showSupportModal,
  } from "$routes/(console)/wizard/support/store";
  import { Click, trackEvent } from "$lib/actions/analytics";
  import {
    localeShortTimezoneName,
    utcHourToLocaleHour,
  } from "$lib/helpers/date";
  import { Card } from "$lib/components/index";
  import { app } from "$lib/stores/app";
  import { currentPlan, organizationList } from "$lib/stores/organization";
  import { isCloud } from "$lib/system";
  import { Typography } from "@appwrite.io/pink-svelte";
  import { base } from "$app/paths";
  import type { Models } from "@appwrite.io/console";

  export let show = false;

  export let showHeader = true;

  $: hasPremiumSupport =
    $currentPlan?.premiumSupport ?? allOrgsHavePremiumSupport ?? false;

  $: allOrgsHavePremiumSupport = $organizationList.teams.every(
    (team) => (team as Models.Organization).billingPlanDetails.premiumSupport,
  );

  // there can only be one free organization
  $: freeOrganization = $organizationList.teams.find(
    (team) => !(team as Models.Organization).billingPlanDetails.premiumSupport,
  );

  $: upgradeURL = `${base}/organization-${freeOrganization?.$id}/change-plan`;

  $: supportTimings = `${utcHourToLocaleHour("04:00")} - ${utcHourToLocaleHour("17:00")} ${localeShortTimezoneName()}`;

  type SupportOption = {
    cta?: string;
    icon: string;
    label: string;
    link?: string;
    description: string;
    showSupport: boolean;
  };

  const supportOptions: SupportOption[] = [
    {
      showSupport: true,
      icon: "support",
      label: "Premium support",
      description: "Get priority email support from the Appwrite team",
    },

    {
      icon: "discord",
      cta: "Discord",
      showSupport: false,
      label: "Community support",
      link: "https://appwrite.io/discord",
      description: "Get support from our community through Discord",
    },
    {
      icon: "github",
      cta: "Open issue",
      showSupport: false,
      label: "Open GitHub issue",
      link: "https://github.com/appwrite/appwrite/issues/new/choose",
      description: "Report a bug or pitch a new feature",
    },
  ];

  const showCloudSupport = (index: number) => {
    return (index === 0 && isCloud) || index > 0;
  };
</script>

<section class="drop-section support-section">
  {#if showHeader}
    <Typography.Title size="s">Support</Typography.Title>
  {/if}

  {#each supportOptions as option, index}
    {#if showCloudSupport(index)}
      <Card
        class="support-option-card "
        style="border-radius: var(--border-radius-small, 8px); --gap-xl: 16px"
      >
        <div class="u-flex u-flex-vertical u-gap-4">
          <Typography.Text variant="m-500">{option.label}</Typography.Text>
          <Typography.Text variant="m-400">
            {option.description}
          </Typography.Text>
        </div>

        {#if option.showSupport}
          <div class="support-premium-row">
            {#if !hasPremiumSupport}
              <Button
                href={upgradeURL}
                on:click={() => {
                  trackEvent(Click.OrganizationClickUpgrade, {
                    from: "button",
                    source: "support_menu",
                  });
                }}
              >
                <span class="text">Get Premium support</span>
              </Button>
            {:else}
              <Button
                secondary
                class="secondary-button"
                on:click={() => {
                  show = false;
                  $showSupportModal = false;
                  wizard.start(SupportWizard);
                }}
              >
                <span class="text">Contact support</span>
              </Button>
            {/if}

            <div class="support-hours">
              <span
                aria-hidden="true"
                class="{isSupportOnline()
                  ? 'icon-check-circle u-color-text-success'
                  : 'icon-x-circle'} u-padding-block-end-1"
              ></span>
              <span class="support-hours-text">{supportTimings}</span>
            </div>
          </div>
        {:else}
          <Button
            href={option.link}
            external
            secondary
            class="secondary-button u-flex u-cross-center u-gap-6"
            on:click={() => {
              trackEvent(Click.OrganizationClickUpgrade, {
                from: "button",
                source: "support_menu",
              });
            }}
          >
            <span class={`icon-${option.icon}`}></span>
            <span>{option.cta}</span>
          </Button>
        {/if}
      </Card>
    {/if}
  {/each}

  {#if isCloud}
    <div class="u-width-full-line">
      {#key $app.themeInUse}
        <iframe
          style="color-scheme: none"
          title="Appwrite Status"
          src={`https://status.appwrite.online/badge?theme=${
            $app.themeInUse === "dark" ? "dark" : "light"
          }`}
          width="250"
          height="30"
          frameborder="0"
          scrolling="no"
        ></iframe>
      {/key}
    </div>
  {/if}
</section>

<style lang="scss">
  .support-section {
    gap: 1rem;
    width: 100%;
    padding: 1rem;
    display: flex;
    flex-direction: column;

    @media (max-width: 768px) {
      padding: 0;
      gap: 1.25rem;
    }
  }

  :global(.u-gap-6) {
    gap: 0.375rem;
  }

  :global(.support-option-card) {
    padding: 0.75rem !important;
  }

  :global(.theme-dark .support-option-card) {
    /* override required due to the card's background color */
    background: var(--bgcolor-neutral-default, #19191c) !important;
  }

  :global(.theme-light .support-option-card) {
    border: 1px solid var(--border-neutral, #ededf0);
    /* override required due to the card's background color */
    background: var(--bgcolor-neutral-default, #fafafb) !important;
  }

  .support-premium-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem 1rem;
  }

  .support-hours {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    min-width: 0;
  }

  .support-hours-text {
    font-size: var(--font-size-xs, 0.75rem);
    line-height: 1.35;
    color: var(--fgcolor-neutral-secondary, #56565c);
  }

  @media (max-width: 520px) {
    .support-premium-row {
      flex-direction: column;
      align-items: stretch;
    }

    .support-hours {
      padding-inline-start: 0.125rem;
    }
  }
</style>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { Button } from "$lib/elements/forms";
  import { wizard } from "$lib/stores/wizard";
  import SupportWizard from "$routes/(console)/supportWizard.svelte";
  import {
    isSupportOnline,
    showSupportModal,
  } from "$routes/(console)/wizard/support/store";
  import { Click, trackEvent } from "$lib/actions/analytics";
  import {
    localeShortTimezoneName,
    utcHourToLocaleHour,
  } from "$lib/helpers/date";
  import { Card } from "$lib/components/index";
  import { app } from "$lib/stores/app";
  import { currentPlan, organizationList } from "$lib/stores/organization";
  import { isCloud } from "$lib/system";
  import { Typography } from "@appwrite.io/pink-svelte";
  import { base } from "$app/paths";
  import type { Models } from "@appwrite.io/console";

  export let show = false;

  export let showHeader = true;

  $: hasPremiumSupport =
    $currentPlan?.premiumSupport ?? allOrgsHavePremiumSupport ?? false;

  $: allOrgsHavePremiumSupport = $organizationList.teams.every(
    (team) => (team as Models.Organization).billingPlanDetails.premiumSupport,
  );

  // there can only be one free organization
  $: freeOrganization = $organizationList.teams.find(
    (team) => !(team as Models.Organization).billingPlanDetails.premiumSupport,
  );

  $: upgradeURL = `${base}/organization-${freeOrganization?.$id}/change-plan`;

  $: supportTimings = `${utcHourToLocaleHour("04:00")} - ${utcHourToLocaleHour("17:00")} ${localeShortTimezoneName()}`;

  type SupportOption = {
    cta?: string;
    icon: string;
    label: string;
    link?: string;
    description: string;
    showSupport: boolean;
  };

  const supportOptions: SupportOption[] = [
    {
      showSupport: true,
      icon: "support",
      label: "Premium support",
      description: "Get priority email support from the Appwrite team",
    },

    {
      icon: "discord",
      cta: "Discord",
      showSupport: false,
      label: "Community support",
      link: "https://appwrite.io/discord",
      description: "Get support from our community through Discord",
    },
    {
      icon: "github",
      cta: "Open issue",
      showSupport: false,
      label: "Open GitHub issue",
      link: "https://github.com/appwrite/appwrite/issues/new/choose",
      description: "Report a bug or pitch a new feature",
    },
  ];

  const showCloudSupport = (index: number) => {
    return (index === 0 && isCloud) || index > 0;
  };
</script>

<section class="drop-section support-section">
  {#if showHeader}
    <Typography.Title size="s">Support</Typography.Title>
  {/if}

  {#each supportOptions as option, index}
    {#if showCloudSupport(index)}
      <Card
        class="support-option-card "
        style="border-radius: var(--border-radius-small, 8px); --gap-xl: 16px"
      >
        <div class="u-flex u-flex-vertical u-gap-4">
          <Typography.Text variant="m-500">{option.label}</Typography.Text>
          <Typography.Text variant="m-400">
            {option.description}
          </Typography.Text>
        </div>

        {#if option.showSupport}
          <div class="support-premium-row">
            {#if !hasPremiumSupport}
              <Button
                href={upgradeURL}
                on:click={() => {
                  trackEvent(Click.OrganizationClickUpgrade, {
                    from: "button",
                    source: "support_menu",
                  });
                }}
              >
                <span class="text">Get Premium support</span>
              </Button>
            {:else}
              <Button
                secondary
                class="secondary-button"
                on:click={() => {
                  show = false;
                  $showSupportModal = false;
                  wizard.start(SupportWizard);
                }}
              >
                <span class="text">Contact support</span>
              </Button>
            {/if}

            <div class="support-hours">
              <span
                aria-hidden="true"
                class="{isSupportOnline()
                  ? 'icon-check-circle u-color-text-success'
                  : 'icon-x-circle'} u-padding-block-end-1"
              ></span>
              <span class="support-hours-text">{supportTimings}</span>
            </div>
          </div>
        {:else}
          <Button
            href={option.link}
            external
            secondary
            class="secondary-button u-flex u-cross-center u-gap-6"
            on:click={() => {
              trackEvent(Click.OrganizationClickUpgrade, {
                from: "button",
                source: "support_menu",
              });
            }}
          >
            <span class={`icon-${option.icon}`}></span>
            <span>{option.cta}</span>
          </Button>
        {/if}
      </Card>
    {/if}
  {/each}

  {#if isCloud}
    <div class="u-width-full-line">
      {#key $app.themeInUse}
        <iframe
          style="color-scheme: none"
          title="Appwrite Status"
          src={`https://status.appwrite.online/badge?theme=${
            $app.themeInUse === "dark" ? "dark" : "light"
          }`}
          width="250"
          height="30"
          frameborder="0"
          scrolling="no"
        >
        </iframe>
      {/key}
    </div>
  {/if}
</section>

<style lang="scss">
  .support-section {
    gap: 1rem;
    width: 100%;
    padding: 1rem;
    display: flex;
    flex-direction: column;

    @media (max-width: 768px) {
      padding: 0;
      gap: 1.25rem;
    }
  }

  :global(.u-gap-6) {
    gap: 0.375rem;
  }

  :global(.support-option-card) {
    padding: 0.75rem !important;
  }

  :global(.theme-dark .support-option-card) {
    /* override required due to the card's background color */
    background: var(--bgcolor-neutral-default, #19191c) !important;
  }

  :global(.theme-light .support-option-card) {
    border: 1px solid var(--border-neutral, #ededf0);
    /* override required due to the card's background color */
    background: var(--bgcolor-neutral-default, #fafafb) !important;
  }

  .support-premium-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem 1rem;
  }

  .support-hours {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    min-width: 0;
  }

  .support-hours-text {
    font-size: var(--font-size-xs, 0.75rem);
    line-height: 1.35;
    color: var(--fgcolor-neutral-secondary, #56565c);
  }

  @media (max-width: 520px) {
    .support-premium-row {
      flex-direction: column;
      align-items: stretch;
    }

    .support-hours {
      padding-inline-start: 0.125rem;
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
@@ -180,10 +180,9 @@
               <span
                 aria-hidden="true"
                 class="{isSupportOnline()
                   ? 'icon-check-circle u-color-text-success'
-                  : 'icon-x-circle'} u-padding-block-end-1">
-              </span>
+                  : 'icon-x-circle'} u-padding-block-end-1"></span>
               <span class="support-hours-text">{supportTimings}</span>
             </div>
           </div>
         {:else}
@@ -215,10 +214,9 @@
           src={`https://status.appwrite.online/badge?theme=${$app.themeInUse === 'dark' ? 'dark' : 'light'}`}
           width="250"
           height="30"
           frameborder="0"
-          scrolling="no">
-        </iframe>
+          scrolling="no"></iframe>
       {/key}
     </div>
   {/if}
 </section>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { Button } from '$lib/elements/forms';
  import { wizard } from '$lib/stores/wizard';
  import SupportWizard from '$routes/(console)/supportWizard.svelte';
  import { isSupportOnline, showSupportModal } from '$routes/(console)/wizard/support/store';
  import { Click, trackEvent } from '$lib/actions/analytics';
  import { localeShortTimezoneName, utcHourToLocaleHour } from '$lib/helpers/date';
  import { Card } from '$lib/components/index';
  import { app } from '$lib/stores/app';
  import { currentPlan, organizationList } from '$lib/stores/organization';
  import { isCloud } from '$lib/system';
  import { Typography } from '@appwrite.io/pink-svelte';
  import { base } from '$app/paths';
  import type { Models } from '@appwrite.io/console';

  export let show = false;

  export let showHeader = true;

  $: hasPremiumSupport = $currentPlan?.premiumSupport ?? allOrgsHavePremiumSupport ?? false;

  $: allOrgsHavePremiumSupport = $organizationList.teams.every(
    (team) => (team as Models.Organization).billingPlanDetails.premiumSupport,
  );

  // there can only be one free organization
  $: freeOrganization = $organizationList.teams.find(
    (team) => !(team as Models.Organization).billingPlanDetails.premiumSupport,
  );

  $: upgradeURL = `${base}/organization-${freeOrganization?.$id}/change-plan`;

  $: supportTimings = `${utcHourToLocaleHour('04:00')} - ${utcHourToLocaleHour('17:00')} ${localeShortTimezoneName()}`;

  type SupportOption = {
    cta?: string;
    icon: string;
    label: string;
    link?: string;
    description: string;
    showSupport: boolean;
  };

  const supportOptions: SupportOption[] = [
    {
      showSupport: true,
      icon: 'support',
      label: 'Premium support',
      description: 'Get priority email support from the Appwrite team',
    },

    {
      icon: 'discord',
      cta: 'Discord',
      showSupport: false,
      label: 'Community support',
      link: 'https://appwrite.io/discord',
      description: 'Get support from our community through Discord',
    },
    {
      icon: 'github',
      cta: 'Open issue',
      showSupport: false,
      label: 'Open GitHub issue',
      link: 'https://github.com/appwrite/appwrite/issues/new/choose',
      description: 'Report a bug or pitch a new feature',
    },
  ];

  const showCloudSupport = (index: number) => {
    return (index === 0 && isCloud) || index > 0;
  };
</script>

<style lang="scss">
  .support-section {
    gap: 1rem;
    width: 100%;
    padding: 1rem;
    display: flex;
    flex-direction: column;

    @media (max-width: 768px) {
      padding: 0;
      gap: 1.25rem;
    }
  }

  :global(.u-gap-6) {
    gap: 0.375rem;
  }

  :global(.support-option-card) {
    padding: 0.75rem !important;
  }

  :global(.theme-dark .support-option-card) {
    /* override required due to the card's background color */
    background: var(--bgcolor-neutral-default, #19191c) !important;
  }

  :global(.theme-light .support-option-card) {
    border: 1px solid var(--border-neutral, #ededf0);
    /* override required due to the card's background color */
    background: var(--bgcolor-neutral-default, #fafafb) !important;
  }

  .support-premium-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem 1rem;
  }

  .support-hours {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    min-width: 0;
  }

  .support-hours-text {
    font-size: var(--font-size-xs, 0.75rem);
    line-height: 1.35;
    color: var(--fgcolor-neutral-secondary, #56565c);
  }

  @media (max-width: 520px) {
    .support-premium-row {
      flex-direction: column;
      align-items: stretch;
    }

    .support-hours {
      padding-inline-start: 0.125rem;
    }
  }
</style>

<section class="drop-section support-section">
  {#if showHeader}
    <Typography.Title size="s">Support</Typography.Title>
  {/if}

  {#each supportOptions as option, index}
    {#if showCloudSupport(index)}
      <Card class="support-option-card " style="border-radius: var(--border-radius-small, 8px); --gap-xl: 16px">
        <div class="u-flex u-flex-vertical u-gap-4">
          <Typography.Text variant="m-500">{option.label}</Typography.Text>
          <Typography.Text variant="m-400">{option.description}</Typography.Text>
        </div>

        {#if option.showSupport}
          <div class="support-premium-row">
            {#if !hasPremiumSupport}
              <Button
                href={upgradeURL}
                on:click={() => {
                  trackEvent(Click.OrganizationClickUpgrade, {
                    from: 'button',
                    source: 'support_menu',
                  });
                }}>
                <span class="text">Get Premium support</span>
              </Button>
            {:else}
              <Button
                secondary
                class="secondary-button"
                on:click={() => {
                  show = false;
                  $showSupportModal = false;
                  wizard.start(SupportWizard);
                }}>
                <span class="text">Contact support</span>
              </Button>
            {/if}

            <div class="support-hours">
              <span
                aria-hidden="true"
                class="{isSupportOnline()
                  ? 'icon-check-circle u-color-text-success'
                  : 'icon-x-circle'} u-padding-block-end-1"></span>
              <span class="support-hours-text">{supportTimings}</span>
            </div>
          </div>
        {:else}
          <Button
            href={option.link}
            external
            secondary
            class="secondary-button u-flex u-cross-center u-gap-6"
            on:click={() => {
              trackEvent(Click.OrganizationClickUpgrade, {
                from: 'button',
                source: 'support_menu',
              });
            }}>
            <span class={`icon-${option.icon}`}></span>
            <span>{option.cta}</span>
          </Button>
        {/if}
      </Card>
    {/if}
  {/each}

  {#if isCloud}
    <div class="u-width-full-line">
      {#key $app.themeInUse}
        <iframe
          style="color-scheme: none"
          title="Appwrite Status"
          src={`https://status.appwrite.online/badge?theme=${$app.themeInUse === 'dark' ? 'dark' : 'light'}`}
          width="250"
          height="30"
          frameborder="0"
          scrolling="no"></iframe>
      {/key}
    </div>
  {/if}
</section>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { Button } from '$lib/elements/forms';
  import { wizard } from '$lib/stores/wizard';
  import SupportWizard from '$routes/(console)/supportWizard.svelte';
  import { isSupportOnline, showSupportModal } from '$routes/(console)/wizard/support/store';
  import { Click, trackEvent } from '$lib/actions/analytics';
  import { localeShortTimezoneName, utcHourToLocaleHour } from '$lib/helpers/date';
  import { Card } from '$lib/components/index';
  import { app } from '$lib/stores/app';
  import { currentPlan, organizationList } from '$lib/stores/organization';
  import { isCloud } from '$lib/system';
  import { Typography } from '@appwrite.io/pink-svelte';
  import { base } from '$app/paths';
  import type { Models } from '@appwrite.io/console';

  export let show = false;

  export let showHeader = true;

  $: hasPremiumSupport = $currentPlan?.premiumSupport ?? allOrgsHavePremiumSupport ?? false;

  $: allOrgsHavePremiumSupport = $organizationList.teams.every(
    (team) => (team as Models.Organization).billingPlanDetails.premiumSupport,
  );

  // there can only be one free organization
  $: freeOrganization = $organizationList.teams.find(
    (team) => !(team as Models.Organization).billingPlanDetails.premiumSupport,
  );

  $: upgradeURL = `${base}/organization-${freeOrganization?.$id}/change-plan`;

  $: supportTimings = `${utcHourToLocaleHour('04:00')} - ${utcHourToLocaleHour('17:00')} ${localeShortTimezoneName()}`;

  type SupportOption = {
    cta?: string;
    icon: string;
    label: string;
    link?: string;
    description: string;
    showSupport: boolean;
  };

  const supportOptions: SupportOption[] = [
    {
      showSupport: true,
      icon: 'support',
      label: 'Premium support',
      description: 'Get priority email support from the Appwrite team',
    },

    {
      icon: 'discord',
      cta: 'Discord',
      showSupport: false,
      label: 'Community support',
      link: 'https://appwrite.io/discord',
      description: 'Get support from our community through Discord',
    },
    {
      icon: 'github',
      cta: 'Open issue',
      showSupport: false,
      label: 'Open GitHub issue',
      link: 'https://github.com/appwrite/appwrite/issues/new/choose',
      description: 'Report a bug or pitch a new feature',
    },
  ];

  const showCloudSupport = (index: number) => {
    return (index === 0 && isCloud) || index > 0;
  };
</script>

<style lang="scss">
  .support-section {
    gap: 1rem;
    width: 100%;
    padding: 1rem;
    display: flex;
    flex-direction: column;

    @media (max-width: 768px) {
      padding: 0;
      gap: 1.25rem;
    }
  }

  :global(.u-gap-6) {
    gap: 0.375rem;
  }

  :global(.support-option-card) {
    padding: 0.75rem !important;
  }

  :global(.theme-dark .support-option-card) {
    /* override required due to the card's background color */
    background: var(--bgcolor-neutral-default, #19191c) !important;
  }

  :global(.theme-light .support-option-card) {
    border: 1px solid var(--border-neutral, #ededf0);
    /* override required due to the card's background color */
    background: var(--bgcolor-neutral-default, #fafafb) !important;
  }

  .support-premium-row {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.75rem 1rem;
  }

  .support-hours {
    display: flex;
    align-items: center;
    gap: 0.375rem;
    min-width: 0;
  }

  .support-hours-text {
    font-size: var(--font-size-xs, 0.75rem);
    line-height: 1.35;
    color: var(--fgcolor-neutral-secondary, #56565c);
  }

  @media (max-width: 520px) {
    .support-premium-row {
      flex-direction: column;
      align-items: stretch;
    }

    .support-hours {
      padding-inline-start: 0.125rem;
    }
  }
</style>

<section class="drop-section support-section">
  {#if showHeader}
    <Typography.Title size="s">Support</Typography.Title>
  {/if}

  {#each supportOptions as option, index}
    {#if showCloudSupport(index)}
      <Card class="support-option-card " style="border-radius: var(--border-radius-small, 8px); --gap-xl: 16px">
        <div class="u-flex u-flex-vertical u-gap-4">
          <Typography.Text variant="m-500">{option.label}</Typography.Text>
          <Typography.Text variant="m-400">{option.description}</Typography.Text>
        </div>

        {#if option.showSupport}
          <div class="support-premium-row">
            {#if !hasPremiumSupport}
              <Button
                href={upgradeURL}
                on:click={() => {
                  trackEvent(Click.OrganizationClickUpgrade, {
                    from: 'button',
                    source: 'support_menu',
                  });
                }}>
                <span class="text">Get Premium support</span>
              </Button>
            {:else}
              <Button
                secondary
                class="secondary-button"
                on:click={() => {
                  show = false;
                  $showSupportModal = false;
                  wizard.start(SupportWizard);
                }}>
                <span class="text">Contact support</span>
              </Button>
            {/if}

            <div class="support-hours">
              <span
                aria-hidden="true"
                class="{isSupportOnline()
                  ? 'icon-check-circle u-color-text-success'
                  : 'icon-x-circle'} u-padding-block-end-1">
              </span>
              <span class="support-hours-text">{supportTimings}</span>
            </div>
          </div>
        {:else}
          <Button
            href={option.link}
            external
            secondary
            class="secondary-button u-flex u-cross-center u-gap-6"
            on:click={() => {
              trackEvent(Click.OrganizationClickUpgrade, {
                from: 'button',
                source: 'support_menu',
              });
            }}>
            <span class={`icon-${option.icon}`}></span>
            <span>{option.cta}</span>
          </Button>
        {/if}
      </Card>
    {/if}
  {/each}

  {#if isCloud}
    <div class="u-width-full-line">
      {#key $app.themeInUse}
        <iframe
          style="color-scheme: none"
          title="Appwrite Status"
          src={`https://status.appwrite.online/badge?theme=${$app.themeInUse === 'dark' ? 'dark' : 'light'}`}
          width="250"
          height="30"
          frameborder="0"
          scrolling="no">
        </iframe>
      {/key}
    </div>
  {/if}
</section>

`````
