# externals/appwrite-console/sidebar.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -116,11 +116,11 @@
 <div
   class="sidebar"
   class:only-mobile-tablet={!project}
   class:no-transitions={$noWidthTransition}
-  style:--overlay-on-neutral={$app.themeInUse === "dark"
-    ? "var(--neutral-750)"
-    : "var(--neutral-100)"}
+  style:--overlay-on-neutral={
+    $app.themeInUse === "dark" ? "var(--neutral-750)" : "var(--neutral-100)"
+  }
 >
   <Sidebar.Base
     bind:state
     resizable
@@ -339,9 +339,10 @@
                 }}
               >
                 <span>Support</span>
                 <svelte:fragment slot="other">
-                  <MobileSupportModal bind:show={$showSupportModal}
+                  <MobileSupportModal
+                    bind:show={$showSupportModal}
                   ></MobileSupportModal>
                 </svelte:fragment>
               </Button.Button>
             </DropList>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { page } from "$app/stores";
  import { app } from "$lib/stores/app";
  import { fade } from "svelte/transition";
  import {
    Icon,
    Sidebar,
    ProgressCircle,
    Tooltip,
    Divider,
    Link,
    Button,
    Layout,
    Avatar,
    Typography,
  } from "@appwrite.io/pink-svelte";

  import {
    IconChartBar,
    IconChatBubble,
    IconCog,
    IconDatabase,
    IconFolder,
    IconGlobeAlt,
    IconLightningBolt,
    IconSearch,
    IconUserGroup,
  } from "@appwrite.io/pink-icons-svelte";
  import { toggleCommandCenter } from "$lib/commandCenter/commandCenter.svelte";
  import { feedback } from "$lib/stores/feedback";
  import { DropList } from "$lib/components/index";
  import type { ComponentType } from "svelte";
  import { showSupportModal } from "$routes/(console)/wizard/support/store";
  import MobileSupportModal from "$routes/(console)/wizard/support/mobileSupportModal.svelte";
  import MobileFeedbackModal from "$routes/(console)/wizard/feedback/mobileFeedbackModal.svelte";
  import {
    getSidebarState,
    isInDatabasesRoute,
    updateSidebarState,
  } from "$lib/helpers/sidebar";
  import { isTabletViewport, isSmallViewport } from "$lib/stores/viewport";
  import { Click, trackEvent } from "$lib/actions/analytics";
  import { bannerSpacing } from "$lib/layout/headerAlert.svelte";

  import type { HTMLAttributes } from "svelte/elements";
  import type { Models } from "@appwrite.io/console";
  import { noWidthTransition } from "$lib/stores/sidebar";
  import { base } from "$app/paths";

  type $$Props = HTMLAttributes<HTMLElement> & {
    state?: "closed" | "open" | "icons";
    project: Models.Project | undefined;
    avatar: string;
    progressCard?: {
      title: string;
      percentage: number;
    };
    sideBarIsOpen: boolean;
    showAccountMenu: boolean;
    subNavigation?: ComponentType;
  };

  export let state: $$Props["state"] = "icons";
  export let project: $$Props["project"];
  export let avatar: $$Props["avatar"];
  export let progressCard: $$Props["progressCard"] = undefined;
  export let sideBarIsOpen: boolean;
  export let showAccountMenu: boolean;
  export let subNavigation = undefined;

  function toggleFeedback() {
    trackEvent(Click.FeedbackSubmitClick);
    feedback.toggleFeedback();
    if ($feedback.notification) {
      feedback.toggleNotification();
      feedback.addVisualization();
    }
  }

  const projectOptions = [
    { name: "Auth", icon: IconUserGroup, slug: "auth", category: "build" },
    {
      name: "Databases",
      icon: IconDatabase,
      slug: "databases",
      category: "build",
    },
    {
      name: "Functions",
      icon: IconLightningBolt,
      slug: "functions",
      category: "build",
    },
    {
      name: "Messaging",
      icon: IconChatBubble,
      slug: "messaging",
      category: "build",
    },
    { name: "Storage", icon: IconFolder, slug: "storage", category: "build" },
    { name: "Sites", icon: IconGlobeAlt, slug: "sites", category: "deploy" },
  ];

  const isSelected = (service: string): boolean => {
    return $page.route.id?.includes(service);
  };

  $: state = $isTabletViewport
    ? "closed"
    : // example: manual resize
      isInDatabasesRoute($page.route)
      ? "icons"
      : getSidebarState();
</script>

<div
  class="sidebar"
  class:only-mobile-tablet={!project}
  class:no-transitions={$noWidthTransition}
  style:--overlay-on-neutral={
    $app.themeInUse === "dark" ? "var(--neutral-750)" : "var(--neutral-100)"
  }
>
  <Sidebar.Base
    bind:state
    resizable
    on:resize={(event) => updateSidebarState(event.detail)}
  >
    <div slot="top">
      <div class="only-mobile-tablet top">
        <div class="icons search-icon">
          <Button.Button
            variant="text"
            on:click={() => {
              toggleCommandCenter();
              state = "closed";
              sideBarIsOpen = false;
            }}
          >
            <Icon icon={IconSearch} color="--fgcolor-neutral-tertiary" />
          </Button.Button>
        </div>
        <Link.Button
          on:click={() => {
            showAccountMenu = !showAccountMenu;
          }}
        >
          <Avatar size="s" src={avatar} />
        </Link.Button>
      </div>
    </div>
    <div slot="middle" class="middle-container" class:icons={state === "icons"}>
      {#if progressCard && project}
        <Tooltip placement="right" disabled={state !== "icons"}>
          <a
            class="progress-card"
            href={`${base}/project-${project?.region}-${project?.$id}/get-started`}
            on:click={() => {
              trackEvent("click_menu_get_started");
              sideBarIsOpen = false;
            }}
          >
            <div class="progressCircle">
              <ProgressCircle size="s" progress={progressCard.percentage} />
            </div>
            {#if state !== "icons"}
              <div class="info" in:fade={{ delay: 200, duration: 200 }}>
                <Typography.Text
                  variant="m-500"
                  color="--fgcolor-neutral-secondary"
                >
                  {progressCard.title}
                </Typography.Text>
                <Typography.Text color="--fgcolor-neutral-secondary">
                  {progressCard.percentage}% complete
                </Typography.Text>
              </div>
            {/if}
          </a>
          <span slot="tooltip">Getting started</span>
        </Tooltip>
      {/if}
      {#if project}
        <Layout.Stack direction="column" gap="s">
          <Tooltip placement="right" disabled={state !== "icons"}>
            <a
              href={`${base}/project-${project.region}-${project.$id}/overview/platforms`}
              class="link"
              class:active={isSelected("overview")}
              on:click={() => {
                trackEvent(Click.MenuOverviewClick);
                sideBarIsOpen = false;
              }}
            >
              <span class="link-icon">
                <Icon icon={IconChartBar} size="s" />
              </span><span
                class:no-text={state === "icons"}
                class:has-text={state === "open"}
                class="link-text"
              >
                Overview
              </span>
            </a>
            <span slot="tooltip">Overview</span>
          </Tooltip>
          <div class="only-mobile divider">
            <Divider />
          </div>
          <div class="products-label-container">
            <span class="products-label" class:hidden={state === "icons"}>
              Build
            </span>
            <span
              class="products-label-indicator"
              class:hidden={state !== "icons"}
            ></span>
          </div>
          {@const buildProjectOptions = projectOptions.filter(
            (projectOption) => projectOption.category === "build",
          )}
          {#each buildProjectOptions as projectOption}
            <Tooltip placement="right" disabled={state !== "icons"}>
              <a
                href={`${base}/project-${project.region}-${project.$id}/${projectOption.slug}`}
                class="link"
                class:active={isSelected(projectOption.slug)}
                on:click={() => {
                  trackEvent(`click_menu_${projectOption.slug}`);
                  sideBarIsOpen = false;
                }}
              >
                <span class="link-icon">
                  <Icon icon={projectOption.icon} size="s" />
                </span><span
                  class:no-text={state === "icons"}
                  class:has-text={state === "open"}
                  class="link-text"
                >
                  {projectOption.name}
                </span>
              </a>
              <span slot="tooltip">{projectOption.name}</span>
            </Tooltip>
          {/each}
          <div class="only-mobile divider">
            <Divider />
          </div>
          <div class="products-label-container">
            <span class="products-label" class:hidden={state === "icons"}>
              Deploy
            </span>
            <span
              class="products-label-indicator"
              class:hidden={state !== "icons"}
            ></span>
          </div>
          {@const deployProjectOptions = projectOptions.filter(
            (projectOption) => projectOption.category === "deploy",
          )}
          {#each deployProjectOptions as projectOption}
            <Tooltip placement="right" disabled={state !== "icons"}>
              <a
                href={`${base}/project-${project.region}-${project.$id}/${projectOption.slug}`}
                class="link"
                class:active={isSelected(projectOption.slug)}
                on:click={() => {
                  trackEvent(`click_menu_${projectOption.slug}`);
                  sideBarIsOpen = false;
                }}
              >
                <span class="link-icon">
                  <Icon icon={projectOption.icon} size="s" />
                </span>
                <span
                  class:no-text={state === "icons"}
                  class:has-text={state === "open"}
                  class="link-text"
                >
                  {projectOption.name}
                </span>
              </a>
              <span slot="tooltip">{projectOption.name}</span>
            </Tooltip>
          {/each}
          {#if project && $isSmallViewport}
            <div class="mobile-tablet-settings">
              <Tooltip placement="right" disabled={state !== "icons"}>
                <a
                  href={`${base}/project-${project.region}-${project.$id}/settings`}
                  on:click={() => {
                    trackEvent("click_menu_settings");
                    sideBarIsOpen = false;
                  }}
                  class="link"
                  class:active={isSelected("/settings") && !isSelected("sites")}
                >
                  <span class="link-icon">
                    <Icon icon={IconCog} size="s" />
                  </span><span
                    class:no-text={state === "icons"}
                    class:has-text={state === "open"}
                    class="link-text"
                  >
                    Settings
                  </span>
                </a>
                <span slot="tooltip">Settings</span>
              </Tooltip>
            </div>
          {/if}
        </Layout.Stack>
      {:else if $isTabletViewport}
        <div class="action-buttons">
          <Layout.Stack direction="column" gap="s">
            <DropList show={$feedback.show} scrollable>
              <Button.Button
                variant="secondary"
                size="s"
                on:click={() => {
                  toggleFeedback();
                  trackEvent(Click.FeedbackSubmitClick, { source: "side_nav" });
                }}
              >
                Feedback
              </Button.Button>
              <svelte:fragment slot="other">
                <MobileFeedbackModal />
              </svelte:fragment>
            </DropList>

            <DropList show={$showSupportModal} scrollable>
              <Button.Button
                variant="secondary"
                size="s"
                on:click={() => {
                  $showSupportModal = true;
                  trackEvent(Click.SupportOpenClick, { source: "side_nav" });
                }}
              >
                <span>Support</span>
                <svelte:fragment slot="other">
                  <MobileSupportModal
                    bind:show={$showSupportModal}
                  ></MobileSupportModal>
                </svelte:fragment>
              </Button.Button>
            </DropList>
          </Layout.Stack>
        </div>
      {/if}
    </div>
    <div slot="bottom" class="bottom" class:icons={state === "icons"}>
      {#if project}
        <div class="only-desktop">
          <Tooltip placement="right" disabled={state !== "icons"}>
            <a
              href={`${base}/project-${project.region}-${project.$id}/settings`}
              class="link"
              on:click={() => {
                trackEvent("click_menu_settings");
              }}
              class:active={isSelected("/settings") && !isSelected("sites")}
            >
              <span class="link-icon">
                <Icon icon={IconCog} size="s" />
              </span><span
                class:no-text={state === "icons"}
                class:has-text={state === "open"}
                class="link-text"
              >
                Settings
              </span>
            </a>
            <span slot="tooltip">Settings</span>
          </Tooltip>
        </div>
      {/if}

      {#if project && $isSmallViewport}
        <div class="action-buttons">
          <Layout.Stack direction="column" gap="s">
            <DropList show={$feedback.show} scrollable>
              <Button.Button
                variant="secondary"
                size="s"
                on:click={() => {
                  toggleFeedback();
                  trackEvent("click_menu_feedback", { source: "side_nav" });
                }}
              >
                <span>Feedback</span>
              </Button.Button>
            </DropList>

            <DropList show={$showSupportModal} scrollable>
              <Button.Button
                variant="secondary"
                size="s"
                on:click={() => {
                  $showSupportModal = true;
                  trackEvent(Click.SupportOpenClick, { source: "side_nav" });
                }}
              >
                <span>Support</span>
              </Button.Button>
            </DropList>
          </Layout.Stack>
        </div>
      {/if}
    </div>
  </Sidebar.Base>
</div>

<div style:--banner-spacing={$bannerSpacing ? $bannerSpacing : undefined}>
  {#if subNavigation}
    <div
      class="sub-navigation"
      class:icons={state === "icons"}
      class:no-transitions={$noWidthTransition}
    >
      <svelte:component this={subNavigation} />
    </div>
  {/if}
</div>

<style lang="scss">
  .sidebar {
    &.no-transitions :global(nav) {
      transition: none !important;
    }
  }

  .middle-container {
    flex: 1;
    overflow-y: visible;
    max-height: none;
  }

  .mobile-tablet-settings {
    display: block;
    margin-top: var(--space-6, 12px);

    &::before {
      content: "";
      display: block;
      height: 1px;
      background: var(--border-neutral, #ededf0);
      margin-bottom: var(--space-6, 12px);
    }

    @media (min-width: 1024px) {
      display: none;
    }
  }

  .link {
    display: flex;
    height: 32px;
    padding: var(--space-4, 8px);
    align-items: center;
    gap: var(--gap-s, 8px);
    flex-shrink: 0;
    border-radius: var(--border-radius-s, 8px);
    transition: all 0.2s ease-in-out;
    text-decoration: none;

    .link-icon {
      height: 16px;
      color: var(--fgcolor-neutral-weak);
      transition: color 0.2s ease-in-out;
    }

    &:hover {
      background: var(--bgcolor-neutral-secondary);

      .link-icon {
        color: var(--fgcolor-neutral-tertiary);
      }
    }

    &:focus-visible {
      background: var(--bgcolor-neutral-secondary);

      /* box-shadow/state/focus */
      box-shadow:
        var(--shadow-offsetx-0, 0px) var(--shadow-offsety-0, 0px) 0 2px
          var(--bgcolor-neutral-default, #fafafb),
        0px 0px 0px 4px var(--border-focus, #818186);
    }

    &:active {
      background: var(--bgcolor-neutral-secondary, #f4f4f7);

      .link-text {
        color: var(--fgcolor-neutral-primary);
      }

      .link-icon {
        color: var(--fgcolor-neutral-tertiary);
      }
    }
  }
  .active {
    background: var(--bgcolor-neutral-secondary, #f4f4f7);
    .link-text {
      color: var(--fgcolor-neutral-primary);
    }
    .link-icon {
      color: var(--fgcolor-neutral-tertiary);
    }
  }

  .icons .link {
    gap: 0;
    width: 32px;
  }

  .search-icon {
    display: flex;
  }

  .link-text {
    width: 128px;
    transition: all 0.2s ease-in-out;
    transition-behavior: allow-discrete;
    opacity: 1;
    visibility: visible;
    color: var(--fgcolor-neutral-secondary, #56565c);
    filter: blur(0);

    &.has-text {
      transition-delay: 0.1s;
    }

    &.no-text {
      visibility: hidden;
      opacity: 0;
      width: 0;
      filter: blur(2px);
      transition-delay: 0s;
    }
  }

  .action-buttons {
    margin-top: var(--gap-s);

    span {
      width: 144px;
      text-align: center;
    }

    :global(div),
    :global(button) {
      width: 100%;
    }
  }

  .top {
    display: flex;
    width: 199px;
    max-height: 48px;
    padding: var(--space-4, 8px) var(--space-7, 16px);
    margin-left: calc(-1 * var(--space-7, 16px));
    justify-content: space-between;
    align-items: center;
    margin-bottom: var(--gap-s, 8px);

    border-bottom: var(--border-width-s, 1px) solid
      var(--border-neutral, #ededf0);
    background: var(--bgcolor-neutral-primary, #fff);
  }

  .products-label-container {
    height: 20px;
    display: flex;
    @media (min-width: 1024px) {
      margin-block-end: var(--space-2, 4px);
      margin-block-start: var(--space-9, 24px);
    }
  }

  .icons .products-label-container {
    margin-block-start: var(--base-20, 20px);
    margin-block-end: var(--base-8, 8px);
  }

  .products-label {
    font-size: var(--font-size-xs);
    color: var(--fgcolor-neutral-tertiary);
  }

  .products-label-indicator {
    border-bottom: 1px solid var(--border-neutral);
    height: 1px;
    width: 18px;
    align-self: center;
    margin-inline: 8px;
    @media (min-width: 1024px) {
      margin-block-end: var(--space-2, 4px);
      margin-block-start: var(--space-9, 24px);
    }
  }

  .hidden,
  .only-desktop {
    display: none;
  }

  .only-mobile {
    display: flex;
  }

  @media (min-width: 768px) {
    .only-mobile {
      display: none;
    }
  }

  @media (min-width: 1024px) {
    .only-mobile,
    .only-mobile-tablet {
      display: none;
    }
    .only-desktop {
      display: inline;
    }
  }

  .progress-card {
    height: 60px;
    width: 168px;
    padding: var(--base-8, 8px);
    display: flex;
    gap: var(--space-5, 10px);
    margin-block-end: var(--space-6, 12px);
    align-self: stretch;
    border-radius: var(--border-radius-s, 8px);
    border: 1px solid var(--border-neutral, #ededf0);
    background: var(--bgcolor-neutral-default, #fafafb);
    transition: all 0.2s ease-in-out;

    @media (min-width: 1024px) {
      width: 166px;
    }

    .info {
      position: absolute;
      display: flex;
      flex-direction: column;
      max-height: 40px;
      overflow: hidden;
      opacity: 1;
      transition: opacity 0.2s ease-in-out 0.2s;
      margin-left: var(--base-36, 36px);
    }

    .progressCircle {
      display: flex;
      height: 100%;
      align-items: center;
    }
  }

  .icons .progress-card {
    width: var(--base-32, 32px);
    border-color: transparent;
    background: transparent;
    padding-left: var(--base-4, 4px);
  }

  .divider {
    margin-block-start: var(--space-2, 4px);
    margin-block-end: var(--space-6, 12px);
    width: 100%;
  }

  :global(button.collapse) {
    transform: translateX(-10px);
  }

  .sub-navigation {
    margin-top: 48px;

    @media (min-width: 1024px) {
      margin-top: var(--banner-spacing, 0px);
      width: 400px;
      height: calc(100vh - 48px);
      display: flex;
      justify-content: flex-end;
      background-color: var(--bgcolor-neutral-primary, #fff);
      z-index: 14;
      position: fixed;
      top: var(--banner-spacing, 48px);
      transition: width 0.2s linear;

      &.icons {
        width: 266px;
        transition: width 0.3s linear;

        &.no-transitions {
          transition: none !important;
        }

        & :global(nav) {
          margin-top: var(--banner-spacing);
        }
      }
    }

    /* when in small or tablet viewport and there's a banner */
    @media (max-width: 1023px) {
      & :global(header) {
        margin-top: var(--banner-spacing);
      }
    }
  }
</style>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { page } from "$app/stores";
  import { app } from "$lib/stores/app";
  import { fade } from "svelte/transition";
  import {
    Icon,
    Sidebar,
    ProgressCircle,
    Tooltip,
    Divider,
    Link,
    Button,
    Layout,
    Avatar,
    Typography,
  } from "@appwrite.io/pink-svelte";

  import {
    IconChartBar,
    IconChatBubble,
    IconCog,
    IconDatabase,
    IconFolder,
    IconGlobeAlt,
    IconLightningBolt,
    IconSearch,
    IconUserGroup,
  } from "@appwrite.io/pink-icons-svelte";
  import { toggleCommandCenter } from "$lib/commandCenter/commandCenter.svelte";
  import { feedback } from "$lib/stores/feedback";
  import { DropList } from "$lib/components/index";
  import type { ComponentType } from "svelte";
  import { showSupportModal } from "$routes/(console)/wizard/support/store";
  import MobileSupportModal from "$routes/(console)/wizard/support/mobileSupportModal.svelte";
  import MobileFeedbackModal from "$routes/(console)/wizard/feedback/mobileFeedbackModal.svelte";
  import {
    getSidebarState,
    isInDatabasesRoute,
    updateSidebarState,
  } from "$lib/helpers/sidebar";
  import { isTabletViewport, isSmallViewport } from "$lib/stores/viewport";
  import { Click, trackEvent } from "$lib/actions/analytics";
  import { bannerSpacing } from "$lib/layout/headerAlert.svelte";

  import type { HTMLAttributes } from "svelte/elements";
  import type { Models } from "@appwrite.io/console";
  import { noWidthTransition } from "$lib/stores/sidebar";
  import { base } from "$app/paths";

  type $$Props = HTMLAttributes<HTMLElement> & {
    state?: "closed" | "open" | "icons";
    project: Models.Project | undefined;
    avatar: string;
    progressCard?: {
      title: string;
      percentage: number;
    };
    sideBarIsOpen: boolean;
    showAccountMenu: boolean;
    subNavigation?: ComponentType;
  };

  export let state: $$Props["state"] = "icons";
  export let project: $$Props["project"];
  export let avatar: $$Props["avatar"];
  export let progressCard: $$Props["progressCard"] = undefined;
  export let sideBarIsOpen: boolean;
  export let showAccountMenu: boolean;
  export let subNavigation = undefined;

  function toggleFeedback() {
    trackEvent(Click.FeedbackSubmitClick);
    feedback.toggleFeedback();
    if ($feedback.notification) {
      feedback.toggleNotification();
      feedback.addVisualization();
    }
  }

  const projectOptions = [
    { name: "Auth", icon: IconUserGroup, slug: "auth", category: "build" },
    {
      name: "Databases",
      icon: IconDatabase,
      slug: "databases",
      category: "build",
    },
    {
      name: "Functions",
      icon: IconLightningBolt,
      slug: "functions",
      category: "build",
    },
    {
      name: "Messaging",
      icon: IconChatBubble,
      slug: "messaging",
      category: "build",
    },
    { name: "Storage", icon: IconFolder, slug: "storage", category: "build" },
    { name: "Sites", icon: IconGlobeAlt, slug: "sites", category: "deploy" },
  ];

  const isSelected = (service: string): boolean => {
    return $page.route.id?.includes(service);
  };

  $: state = $isTabletViewport
    ? "closed"
    : // example: manual resize
      isInDatabasesRoute($page.route)
      ? "icons"
      : getSidebarState();
</script>

<div
  class="sidebar"
  class:only-mobile-tablet={!project}
  class:no-transitions={$noWidthTransition}
  style:--overlay-on-neutral={$app.themeInUse === "dark"
    ? "var(--neutral-750)"
    : "var(--neutral-100)"}
>
  <Sidebar.Base
    bind:state
    resizable
    on:resize={(event) => updateSidebarState(event.detail)}
  >
    <div slot="top">
      <div class="only-mobile-tablet top">
        <div class="icons search-icon">
          <Button.Button
            variant="text"
            on:click={() => {
              toggleCommandCenter();
              state = "closed";
              sideBarIsOpen = false;
            }}
          >
            <Icon icon={IconSearch} color="--fgcolor-neutral-tertiary" />
          </Button.Button>
        </div>
        <Link.Button
          on:click={() => {
            showAccountMenu = !showAccountMenu;
          }}
        >
          <Avatar size="s" src={avatar} />
        </Link.Button>
      </div>
    </div>
    <div slot="middle" class="middle-container" class:icons={state === "icons"}>
      {#if progressCard && project}
        <Tooltip placement="right" disabled={state !== "icons"}>
          <a
            class="progress-card"
            href={`${base}/project-${project?.region}-${project?.$id}/get-started`}
            on:click={() => {
              trackEvent("click_menu_get_started");
              sideBarIsOpen = false;
            }}
          >
            <div class="progressCircle">
              <ProgressCircle size="s" progress={progressCard.percentage} />
            </div>
            {#if state !== "icons"}
              <div class="info" in:fade={{ delay: 200, duration: 200 }}>
                <Typography.Text
                  variant="m-500"
                  color="--fgcolor-neutral-secondary"
                >
                  {progressCard.title}
                </Typography.Text>
                <Typography.Text color="--fgcolor-neutral-secondary">
                  {progressCard.percentage}% complete
                </Typography.Text>
              </div>
            {/if}
          </a>
          <span slot="tooltip">Getting started</span>
        </Tooltip>
      {/if}
      {#if project}
        <Layout.Stack direction="column" gap="s">
          <Tooltip placement="right" disabled={state !== "icons"}>
            <a
              href={`${base}/project-${project.region}-${project.$id}/overview/platforms`}
              class="link"
              class:active={isSelected("overview")}
              on:click={() => {
                trackEvent(Click.MenuOverviewClick);
                sideBarIsOpen = false;
              }}
            >
              <span class="link-icon">
                <Icon icon={IconChartBar} size="s" />
              </span><span
                class:no-text={state === "icons"}
                class:has-text={state === "open"}
                class="link-text"
              >
                Overview
              </span>
            </a>
            <span slot="tooltip">Overview</span>
          </Tooltip>
          <div class="only-mobile divider">
            <Divider />
          </div>
          <div class="products-label-container">
            <span class="products-label" class:hidden={state === "icons"}>
              Build
            </span>
            <span
              class="products-label-indicator"
              class:hidden={state !== "icons"}
            ></span>
          </div>
          {@const buildProjectOptions = projectOptions.filter(
            (projectOption) => projectOption.category === "build",
          )}
          {#each buildProjectOptions as projectOption}
            <Tooltip placement="right" disabled={state !== "icons"}>
              <a
                href={`${base}/project-${project.region}-${project.$id}/${projectOption.slug}`}
                class="link"
                class:active={isSelected(projectOption.slug)}
                on:click={() => {
                  trackEvent(`click_menu_${projectOption.slug}`);
                  sideBarIsOpen = false;
                }}
              >
                <span class="link-icon">
                  <Icon icon={projectOption.icon} size="s" />
                </span><span
                  class:no-text={state === "icons"}
                  class:has-text={state === "open"}
                  class="link-text"
                >
                  {projectOption.name}
                </span>
              </a>
              <span slot="tooltip">{projectOption.name}</span>
            </Tooltip>
          {/each}
          <div class="only-mobile divider">
            <Divider />
          </div>
          <div class="products-label-container">
            <span class="products-label" class:hidden={state === "icons"}>
              Deploy
            </span>
            <span
              class="products-label-indicator"
              class:hidden={state !== "icons"}
            ></span>
          </div>
          {@const deployProjectOptions = projectOptions.filter(
            (projectOption) => projectOption.category === "deploy",
          )}
          {#each deployProjectOptions as projectOption}
            <Tooltip placement="right" disabled={state !== "icons"}>
              <a
                href={`${base}/project-${project.region}-${project.$id}/${projectOption.slug}`}
                class="link"
                class:active={isSelected(projectOption.slug)}
                on:click={() => {
                  trackEvent(`click_menu_${projectOption.slug}`);
                  sideBarIsOpen = false;
                }}
              >
                <span class="link-icon">
                  <Icon icon={projectOption.icon} size="s" />
                </span>
                <span
                  class:no-text={state === "icons"}
                  class:has-text={state === "open"}
                  class="link-text"
                >
                  {projectOption.name}
                </span>
              </a>
              <span slot="tooltip">{projectOption.name}</span>
            </Tooltip>
          {/each}
          {#if project && $isSmallViewport}
            <div class="mobile-tablet-settings">
              <Tooltip placement="right" disabled={state !== "icons"}>
                <a
                  href={`${base}/project-${project.region}-${project.$id}/settings`}
                  on:click={() => {
                    trackEvent("click_menu_settings");
                    sideBarIsOpen = false;
                  }}
                  class="link"
                  class:active={isSelected("/settings") && !isSelected("sites")}
                >
                  <span class="link-icon">
                    <Icon icon={IconCog} size="s" />
                  </span><span
                    class:no-text={state === "icons"}
                    class:has-text={state === "open"}
                    class="link-text"
                  >
                    Settings
                  </span>
                </a>
                <span slot="tooltip">Settings</span>
              </Tooltip>
            </div>
          {/if}
        </Layout.Stack>
      {:else if $isTabletViewport}
        <div class="action-buttons">
          <Layout.Stack direction="column" gap="s">
            <DropList show={$feedback.show} scrollable>
              <Button.Button
                variant="secondary"
                size="s"
                on:click={() => {
                  toggleFeedback();
                  trackEvent(Click.FeedbackSubmitClick, { source: "side_nav" });
                }}
              >
                Feedback
              </Button.Button>
              <svelte:fragment slot="other">
                <MobileFeedbackModal />
              </svelte:fragment>
            </DropList>

            <DropList show={$showSupportModal} scrollable>
              <Button.Button
                variant="secondary"
                size="s"
                on:click={() => {
                  $showSupportModal = true;
                  trackEvent(Click.SupportOpenClick, { source: "side_nav" });
                }}
              >
                <span>Support</span>
                <svelte:fragment slot="other">
                  <MobileSupportModal bind:show={$showSupportModal}
                  ></MobileSupportModal>
                </svelte:fragment>
              </Button.Button>
            </DropList>
          </Layout.Stack>
        </div>
      {/if}
    </div>
    <div slot="bottom" class="bottom" class:icons={state === "icons"}>
      {#if project}
        <div class="only-desktop">
          <Tooltip placement="right" disabled={state !== "icons"}>
            <a
              href={`${base}/project-${project.region}-${project.$id}/settings`}
              class="link"
              on:click={() => {
                trackEvent("click_menu_settings");
              }}
              class:active={isSelected("/settings") && !isSelected("sites")}
            >
              <span class="link-icon">
                <Icon icon={IconCog} size="s" />
              </span><span
                class:no-text={state === "icons"}
                class:has-text={state === "open"}
                class="link-text"
              >
                Settings
              </span>
            </a>
            <span slot="tooltip">Settings</span>
          </Tooltip>
        </div>
      {/if}

      {#if project && $isSmallViewport}
        <div class="action-buttons">
          <Layout.Stack direction="column" gap="s">
            <DropList show={$feedback.show} scrollable>
              <Button.Button
                variant="secondary"
                size="s"
                on:click={() => {
                  toggleFeedback();
                  trackEvent("click_menu_feedback", { source: "side_nav" });
                }}
              >
                <span>Feedback</span>
              </Button.Button>
            </DropList>

            <DropList show={$showSupportModal} scrollable>
              <Button.Button
                variant="secondary"
                size="s"
                on:click={() => {
                  $showSupportModal = true;
                  trackEvent(Click.SupportOpenClick, { source: "side_nav" });
                }}
              >
                <span>Support</span>
              </Button.Button>
            </DropList>
          </Layout.Stack>
        </div>
      {/if}
    </div>
  </Sidebar.Base>
</div>

<div style:--banner-spacing={$bannerSpacing ? $bannerSpacing : undefined}>
  {#if subNavigation}
    <div
      class="sub-navigation"
      class:icons={state === "icons"}
      class:no-transitions={$noWidthTransition}
    >
      <svelte:component this={subNavigation} />
    </div>
  {/if}
</div>

<style lang="scss">
  .sidebar {
    &.no-transitions :global(nav) {
      transition: none !important;
    }
  }

  .middle-container {
    flex: 1;
    overflow-y: visible;
    max-height: none;
  }

  .mobile-tablet-settings {
    display: block;
    margin-top: var(--space-6, 12px);

    &::before {
      content: "";
      display: block;
      height: 1px;
      background: var(--border-neutral, #ededf0);
      margin-bottom: var(--space-6, 12px);
    }

    @media (min-width: 1024px) {
      display: none;
    }
  }

  .link {
    display: flex;
    height: 32px;
    padding: var(--space-4, 8px);
    align-items: center;
    gap: var(--gap-s, 8px);
    flex-shrink: 0;
    border-radius: var(--border-radius-s, 8px);
    transition: all 0.2s ease-in-out;
    text-decoration: none;

    .link-icon {
      height: 16px;
      color: var(--fgcolor-neutral-weak);
      transition: color 0.2s ease-in-out;
    }

    &:hover {
      background: var(--bgcolor-neutral-secondary);

      .link-icon {
        color: var(--fgcolor-neutral-tertiary);
      }
    }

    &:focus-visible {
      background: var(--bgcolor-neutral-secondary);

      /* box-shadow/state/focus */
      box-shadow:
        var(--shadow-offsetx-0, 0px) var(--shadow-offsety-0, 0px) 0 2px
          var(--bgcolor-neutral-default, #fafafb),
        0px 0px 0px 4px var(--border-focus, #818186);
    }

    &:active {
      background: var(--bgcolor-neutral-secondary, #f4f4f7);

      .link-text {
        color: var(--fgcolor-neutral-primary);
      }

      .link-icon {
        color: var(--fgcolor-neutral-tertiary);
      }
    }
  }
  .active {
    background: var(--bgcolor-neutral-secondary, #f4f4f7);
    .link-text {
      color: var(--fgcolor-neutral-primary);
    }
    .link-icon {
      color: var(--fgcolor-neutral-tertiary);
    }
  }

  .icons .link {
    gap: 0;
    width: 32px;
  }

  .search-icon {
    display: flex;
  }

  .link-text {
    width: 128px;
    transition: all 0.2s ease-in-out;
    transition-behavior: allow-discrete;
    opacity: 1;
    visibility: visible;
    color: var(--fgcolor-neutral-secondary, #56565c);
    filter: blur(0);

    &.has-text {
      transition-delay: 0.1s;
    }

    &.no-text {
      visibility: hidden;
      opacity: 0;
      width: 0;
      filter: blur(2px);
      transition-delay: 0s;
    }
  }

  .action-buttons {
    margin-top: var(--gap-s);

    span {
      width: 144px;
      text-align: center;
    }

    :global(div),
    :global(button) {
      width: 100%;
    }
  }

  .top {
    display: flex;
    width: 199px;
    max-height: 48px;
    padding: var(--space-4, 8px) var(--space-7, 16px);
    margin-left: calc(-1 * var(--space-7, 16px));
    justify-content: space-between;
    align-items: center;
    margin-bottom: var(--gap-s, 8px);

    border-bottom: var(--border-width-s, 1px) solid
      var(--border-neutral, #ededf0);
    background: var(--bgcolor-neutral-primary, #fff);
  }

  .products-label-container {
    height: 20px;
    display: flex;
    @media (min-width: 1024px) {
      margin-block-end: var(--space-2, 4px);
      margin-block-start: var(--space-9, 24px);
    }
  }

  .icons .products-label-container {
    margin-block-start: var(--base-20, 20px);
    margin-block-end: var(--base-8, 8px);
  }

  .products-label {
    font-size: var(--font-size-xs);
    color: var(--fgcolor-neutral-tertiary);
  }

  .products-label-indicator {
    border-bottom: 1px solid var(--border-neutral);
    height: 1px;
    width: 18px;
    align-self: center;
    margin-inline: 8px;
    @media (min-width: 1024px) {
      margin-block-end: var(--space-2, 4px);
      margin-block-start: var(--space-9, 24px);
    }
  }

  .hidden,
  .only-desktop {
    display: none;
  }

  .only-mobile {
    display: flex;
  }

  @media (min-width: 768px) {
    .only-mobile {
      display: none;
    }
  }

  @media (min-width: 1024px) {
    .only-mobile,
    .only-mobile-tablet {
      display: none;
    }
    .only-desktop {
      display: inline;
    }
  }

  .progress-card {
    height: 60px;
    width: 168px;
    padding: var(--base-8, 8px);
    display: flex;
    gap: var(--space-5, 10px);
    margin-block-end: var(--space-6, 12px);
    align-self: stretch;
    border-radius: var(--border-radius-s, 8px);
    border: 1px solid var(--border-neutral, #ededf0);
    background: var(--bgcolor-neutral-default, #fafafb);
    transition: all 0.2s ease-in-out;

    @media (min-width: 1024px) {
      width: 166px;
    }

    .info {
      position: absolute;
      display: flex;
      flex-direction: column;
      max-height: 40px;
      overflow: hidden;
      opacity: 1;
      transition: opacity 0.2s ease-in-out 0.2s;
      margin-left: var(--base-36, 36px);
    }

    .progressCircle {
      display: flex;
      height: 100%;
      align-items: center;
    }
  }

  .icons .progress-card {
    width: var(--base-32, 32px);
    border-color: transparent;
    background: transparent;
    padding-left: var(--base-4, 4px);
  }

  .divider {
    margin-block-start: var(--space-2, 4px);
    margin-block-end: var(--space-6, 12px);
    width: 100%;
  }

  :global(button.collapse) {
    transform: translateX(-10px);
  }

  .sub-navigation {
    margin-top: 48px;

    @media (min-width: 1024px) {
      margin-top: var(--banner-spacing, 0px);
      width: 400px;
      height: calc(100vh - 48px);
      display: flex;
      justify-content: flex-end;
      background-color: var(--bgcolor-neutral-primary, #fff);
      z-index: 14;
      position: fixed;
      top: var(--banner-spacing, 48px);
      transition: width 0.2s linear;

      &.icons {
        width: 266px;
        transition: width 0.3s linear;

        &.no-transitions {
          transition: none !important;
        }

        & :global(nav) {
          margin-top: var(--banner-spacing);
        }
      }
    }

    /* when in small or tablet viewport and there's a banner */
    @media (max-width: 1023px) {
      & :global(header) {
        margin-top: var(--banner-spacing);
      }
    }
  }
</style>

`````
