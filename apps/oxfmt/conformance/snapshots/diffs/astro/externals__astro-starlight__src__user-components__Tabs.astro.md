# externals/astro-starlight/src/user-components/Tabs.astro

## Option 1

`````json
{"printWidth":80,"astro":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -54,45 +54,49 @@
 const { html, panels } = processPanels(panelHtml, tabInstanceCount);
 ---
 
 {/* Inlined to avoid a flash of invalid active tab. */}
-{shouldRenderSyncedTabsRestoreScript && <script is:inline>
-  (() => {
-    class StarlightTabsRestore extends HTMLElement {
-      connectedCallback() {
-        const starlightTabs = this.closest("starlight-tabs");
-        if (
-          !(starlightTabs instanceof HTMLElement) ||
-          typeof localStorage === "undefined"
-        )
-          return;
-        const syncKey = starlightTabs.dataset.syncKey;
-        if (!syncKey) return;
-        const label = localStorage.getItem(`starlight-synced-tabs__${syncKey}`);
-        if (!label) return;
-        const tabs = [...starlightTabs?.querySelectorAll('[role="tab"]')];
-        const tabIndexToRestore = tabs.findIndex(
-          (tab) =>
-            tab instanceof HTMLAnchorElement &&
-            tab.textContent?.trim() === label,
-        );
-        const panels = starlightTabs?.querySelectorAll(
-          ':scope > [role="tabpanel"]',
-        );
-        const newTab = tabs[tabIndexToRestore];
-        const newPanel = panels[tabIndexToRestore];
-        if (tabIndexToRestore < 1 || !newTab || !newPanel) return;
-        tabs[0]?.setAttribute("aria-selected", "false");
-        tabs[0]?.setAttribute("tabindex", "-1");
-        panels?.[0]?.setAttribute("hidden", "true");
-        newTab.removeAttribute("tabindex");
-        newTab.setAttribute("aria-selected", "true");
-        newPanel.removeAttribute("hidden");
+{shouldRenderSyncedTabsRestoreScript && (
+  <script is:inline>
+    (() => {
+      class StarlightTabsRestore extends HTMLElement {
+        connectedCallback() {
+          const starlightTabs = this.closest("starlight-tabs");
+          if (
+            !(starlightTabs instanceof HTMLElement) ||
+            typeof localStorage === "undefined"
+          )
+            return;
+          const syncKey = starlightTabs.dataset.syncKey;
+          if (!syncKey) return;
+          const label = localStorage.getItem(
+            `starlight-synced-tabs__${syncKey}`,
+          );
+          if (!label) return;
+          const tabs = [...starlightTabs?.querySelectorAll('[role="tab"]')];
+          const tabIndexToRestore = tabs.findIndex(
+            (tab) =>
+              tab instanceof HTMLAnchorElement &&
+              tab.textContent?.trim() === label,
+          );
+          const panels = starlightTabs?.querySelectorAll(
+            ':scope > [role="tabpanel"]',
+          );
+          const newTab = tabs[tabIndexToRestore];
+          const newPanel = panels[tabIndexToRestore];
+          if (tabIndexToRestore < 1 || !newTab || !newPanel) return;
+          tabs[0]?.setAttribute("aria-selected", "false");
+          tabs[0]?.setAttribute("tabindex", "-1");
+          panels?.[0]?.setAttribute("hidden", "true");
+          newTab.removeAttribute("tabindex");
+          newTab.setAttribute("aria-selected", "true");
+          newPanel.removeAttribute("hidden");
+        }
       }
-    }
-    customElements.define("starlight-tabs-restore", StarlightTabsRestore);
-  })();
-</script>}
+      customElements.define("starlight-tabs-restore", StarlightTabsRestore);
+    })();
+  </script>
+)}
 
 <starlight-tabs data-sync-key={syncKey}>
   {panels && (
     <div class="tablist-wrapper not-content">

`````

### Actual (oxfmt)

`````astro
---
import Icon from "./Icon.astro";
import { processPanels } from "./tabs-processor";

interface Props {
  syncKey?: string;
}

const { syncKey } = Astro.props;

// Some tab functionality has to be co-ordinated across multiple instances for each page. To do
// this, we keep track of page-level state in symbol-keyed variables in `Astro.locals`, which is a
// fresh object for each new page. The keys are not typed globally to avoid Starlight users
// getting autocomplete for them and using symbols reduces the risk of potential clashes with
// user-defined variables.
//
// We store data for:
//
// - The number of tabs rendered on the current page, so that each set can have unique IDs.
//
// - Synced tabs, which are persisted across pages using `localStorage`. The script used to restore
// the active tab for a given sync key has a few requirements:
//   - The script should only be included when at least one set of synced tabs is present on the page.
//   - The script should be inlined to avoid a flash of invalid active tab.
//   - The script should only be included once per page.
//
//   The restore script defines a custom element `starlight-tabs-restore` that will be included in
//   each set of synced tabs to restore the active tab based on the persisted value using the
//   `connectedCallback` lifecycle method. To ensure this callback can access all tabs and panels for
//   the current set of tabs, the script should be rendered before the tabs themselves.

const didRenderSyncedTabsRestoreScriptSymbol = Symbol.for(
  "starlight:did-render-synced-tabs-restore-script",
);
const tabInstanceCountSymbol = Symbol.for("starlight:tab-instance-count");

const locals = Astro.locals as App.Locals & {
  [didRenderSyncedTabsRestoreScriptSymbol]?: boolean;
  [tabInstanceCountSymbol]?: number;
};

const isSynced = syncKey !== undefined;
const shouldRenderSyncedTabsRestoreScript =
  isSynced && locals[didRenderSyncedTabsRestoreScriptSymbol] !== true;

if (isSynced) {
  locals[didRenderSyncedTabsRestoreScriptSymbol] = true;
}

locals[tabInstanceCountSymbol] ??= 0;
const tabInstanceCount = locals[tabInstanceCountSymbol]++;

const panelHtml = await Astro.slots.render("default");
const { html, panels } = processPanels(panelHtml, tabInstanceCount);
---

{/* Inlined to avoid a flash of invalid active tab. */}
{shouldRenderSyncedTabsRestoreScript && (
  <script is:inline>
    (() => {
      class StarlightTabsRestore extends HTMLElement {
        connectedCallback() {
          const starlightTabs = this.closest("starlight-tabs");
          if (
            !(starlightTabs instanceof HTMLElement) ||
            typeof localStorage === "undefined"
          )
            return;
          const syncKey = starlightTabs.dataset.syncKey;
          if (!syncKey) return;
          const label = localStorage.getItem(
            `starlight-synced-tabs__${syncKey}`,
          );
          if (!label) return;
          const tabs = [...starlightTabs?.querySelectorAll('[role="tab"]')];
          const tabIndexToRestore = tabs.findIndex(
            (tab) =>
              tab instanceof HTMLAnchorElement &&
              tab.textContent?.trim() === label,
          );
          const panels = starlightTabs?.querySelectorAll(
            ':scope > [role="tabpanel"]',
          );
          const newTab = tabs[tabIndexToRestore];
          const newPanel = panels[tabIndexToRestore];
          if (tabIndexToRestore < 1 || !newTab || !newPanel) return;
          tabs[0]?.setAttribute("aria-selected", "false");
          tabs[0]?.setAttribute("tabindex", "-1");
          panels?.[0]?.setAttribute("hidden", "true");
          newTab.removeAttribute("tabindex");
          newTab.setAttribute("aria-selected", "true");
          newPanel.removeAttribute("hidden");
        }
      }
      customElements.define("starlight-tabs-restore", StarlightTabsRestore);
    })();
  </script>
)}

<starlight-tabs data-sync-key={syncKey}>
  {panels && (
    <div class="tablist-wrapper not-content">
      <ul role="tablist">
        {panels.map(({ icon, label, panelId, tabId }, idx) => (
          <li role="presentation" class="tab">
            <a
              role="tab"
              href={"#" + panelId}
              id={tabId}
              aria-selected={idx === 0 ? "true" : "false"}
              tabindex={idx !== 0 ? -1 : 0}
            >
              {icon && <Icon name={icon} />}
              {label}
            </a>
          </li>
        ))}
      </ul>
    </div>
  )}
  <Fragment set:html={html} />
  {isSynced && <starlight-tabs-restore />}
</starlight-tabs>

<style>
  @layer starlight.components {
    starlight-tabs {
      display: block;
    }

    .tablist-wrapper {
      overflow-x: auto;
    }

    [role="tablist"] {
      display: flex;
      list-style: none;
      border-bottom: 2px solid var(--sl-color-gray-5);
      padding: 0;
    }

    .tab {
      display: flex;
    }
    .tab > [role="tab"] {
      --sl-tab-color-border: var(--sl-color-gray-5);
      display: flex;
      align-items: center;
      gap: 0.5rem;
      line-height: var(--sl-line-height-headings);
      padding: 0.275rem 1.25rem;
      text-decoration: none;
      box-shadow: 0 2px 0 var(--sl-tab-color-border);
      color: var(--sl-color-gray-3);
      outline-offset: var(--sl-outline-offset-inside);
      overflow-wrap: initial;
    }
    .tab [role="tab"][aria-selected="true"] {
      --sl-tab-color-border: var(--sl-color-text-accent);
      color: var(--sl-color-white);
      font-weight: 600;
    }

    .tablist-wrapper ~ :global([role="tabpanel"]) {
      margin-top: 1rem;
    }
  }
</style>

<script>
  class StarlightTabs extends HTMLElement {
    // A map of sync keys to all tabs that are synced to that key.
    static #syncedTabs = new Map<string, StarlightTabs[]>();

    tabs: HTMLAnchorElement[];
    panels: HTMLElement[];
    #syncKey: string | undefined;
    // The storage key prefix should be in sync with the one used in the restore script.
    #storageKeyPrefix = "starlight-synced-tabs__";

    constructor() {
      super();
      const tablist = this.querySelector<HTMLUListElement>('[role="tablist"]')!;
      this.tabs = [
        ...tablist.querySelectorAll<HTMLAnchorElement>('[role="tab"]'),
      ];
      this.panels = [
        ...this.querySelectorAll<HTMLElement>(':scope > [role="tabpanel"]'),
      ];
      this.#syncKey = this.dataset.syncKey;

      if (this.#syncKey) {
        const syncedTabs = StarlightTabs.#syncedTabs.get(this.#syncKey) ?? [];
        syncedTabs.push(this);
        StarlightTabs.#syncedTabs.set(this.#syncKey, syncedTabs);
      }

      this.tabs.forEach((tab, i) => {
        // Handle clicks for mouse users
        tab.addEventListener("click", (e) => {
          e.preventDefault();
          const currentTab = tablist.querySelector('[aria-selected="true"]');
          if (e.currentTarget !== currentTab) {
            this.switchTab(e.currentTarget as HTMLAnchorElement, i);
          }
        });

        // Handle keyboard input
        tab.addEventListener("keydown", (e) => {
          const index = this.tabs.indexOf(e.currentTarget as any);
          // Work out which key the user is pressing and
          // Calculate the new tab's index where appropriate
          const nextIndex =
            e.key === "ArrowLeft"
              ? index - 1
              : e.key === "ArrowRight"
                ? index + 1
                : e.key === "Home"
                  ? 0
                  : e.key === "End"
                    ? this.tabs.length - 1
                    : null;
          if (nextIndex === null) return;
          if (this.tabs[nextIndex]) {
            e.preventDefault();
            this.switchTab(this.tabs[nextIndex], nextIndex);
          }
        });
      });
    }

    switchTab(
      newTab: HTMLAnchorElement | null | undefined,
      index: number,
      shouldSync = true,
    ) {
      if (!newTab) return;

      // If tabs should be synced, we store the current position so we can restore it after
      // switching tabs to prevent the page from jumping when the new tab content is of a different
      // height than the previous tab.
      const previousTabsOffset = shouldSync
        ? this.getBoundingClientRect().top
        : 0;

      // Mark all tabs as unselected and hide all tab panels.
      this.tabs.forEach((tab) => {
        tab.setAttribute("aria-selected", "false");
        tab.setAttribute("tabindex", "-1");
      });
      this.panels.forEach((oldPanel) => {
        oldPanel.hidden = true;
      });

      // Show new panel and mark new tab as selected.
      const newPanel = this.panels[index];
      if (newPanel) newPanel.hidden = false;
      // Restore active tab to the default tab order.
      newTab.removeAttribute("tabindex");
      newTab.setAttribute("aria-selected", "true");
      if (shouldSync) {
        newTab.focus();
        StarlightTabs.#syncTabs(this, newTab);
        window.scrollTo({
          top:
            window.scrollY +
            (this.getBoundingClientRect().top - previousTabsOffset),
          behavior: "instant",
        });
      }
    }

    #persistSyncedTabs(label: string) {
      if (!this.#syncKey || typeof localStorage === "undefined") return;
      localStorage.setItem(this.#storageKeyPrefix + this.#syncKey, label);
    }

    static #syncTabs(emitter: StarlightTabs, newTab: HTMLAnchorElement) {
      const syncKey = emitter.#syncKey;
      const label = StarlightTabs.#getTabLabel(newTab);
      if (!syncKey || !label) return;
      const syncedTabs = StarlightTabs.#syncedTabs.get(syncKey);
      if (!syncedTabs) return;

      for (const receiver of syncedTabs) {
        if (receiver === emitter) continue;
        const labelIndex = receiver.tabs.findIndex(
          (tab) => StarlightTabs.#getTabLabel(tab) === label,
        );
        if (labelIndex === -1) continue;
        receiver.switchTab(receiver.tabs[labelIndex], labelIndex, false);
      }

      emitter.#persistSyncedTabs(label);
    }

    static #getTabLabel(tab: HTMLAnchorElement) {
      // `textContent` returns the content of all elements. In the case of a tab with an icon, this
      // could potentially include extra spaces due to the presence of the SVG icon.
      // To sync tabs with the same sync key and label, no matter the presence of an icon, we trim
      // these extra spaces.
      return tab.textContent?.trim();
    }
  }

  customElements.define("starlight-tabs", StarlightTabs);
</script>

`````

### Expected (prettier)

`````astro
---
import Icon from "./Icon.astro";
import { processPanels } from "./tabs-processor";

interface Props {
  syncKey?: string;
}

const { syncKey } = Astro.props;

// Some tab functionality has to be co-ordinated across multiple instances for each page. To do
// this, we keep track of page-level state in symbol-keyed variables in `Astro.locals`, which is a
// fresh object for each new page. The keys are not typed globally to avoid Starlight users
// getting autocomplete for them and using symbols reduces the risk of potential clashes with
// user-defined variables.
//
// We store data for:
//
// - The number of tabs rendered on the current page, so that each set can have unique IDs.
//
// - Synced tabs, which are persisted across pages using `localStorage`. The script used to restore
// the active tab for a given sync key has a few requirements:
//   - The script should only be included when at least one set of synced tabs is present on the page.
//   - The script should be inlined to avoid a flash of invalid active tab.
//   - The script should only be included once per page.
//
//   The restore script defines a custom element `starlight-tabs-restore` that will be included in
//   each set of synced tabs to restore the active tab based on the persisted value using the
//   `connectedCallback` lifecycle method. To ensure this callback can access all tabs and panels for
//   the current set of tabs, the script should be rendered before the tabs themselves.

const didRenderSyncedTabsRestoreScriptSymbol = Symbol.for(
  "starlight:did-render-synced-tabs-restore-script",
);
const tabInstanceCountSymbol = Symbol.for("starlight:tab-instance-count");

const locals = Astro.locals as App.Locals & {
  [didRenderSyncedTabsRestoreScriptSymbol]?: boolean;
  [tabInstanceCountSymbol]?: number;
};

const isSynced = syncKey !== undefined;
const shouldRenderSyncedTabsRestoreScript =
  isSynced && locals[didRenderSyncedTabsRestoreScriptSymbol] !== true;

if (isSynced) {
  locals[didRenderSyncedTabsRestoreScriptSymbol] = true;
}

locals[tabInstanceCountSymbol] ??= 0;
const tabInstanceCount = locals[tabInstanceCountSymbol]++;

const panelHtml = await Astro.slots.render("default");
const { html, panels } = processPanels(panelHtml, tabInstanceCount);
---

{/* Inlined to avoid a flash of invalid active tab. */}
{shouldRenderSyncedTabsRestoreScript && <script is:inline>
  (() => {
    class StarlightTabsRestore extends HTMLElement {
      connectedCallback() {
        const starlightTabs = this.closest("starlight-tabs");
        if (
          !(starlightTabs instanceof HTMLElement) ||
          typeof localStorage === "undefined"
        )
          return;
        const syncKey = starlightTabs.dataset.syncKey;
        if (!syncKey) return;
        const label = localStorage.getItem(`starlight-synced-tabs__${syncKey}`);
        if (!label) return;
        const tabs = [...starlightTabs?.querySelectorAll('[role="tab"]')];
        const tabIndexToRestore = tabs.findIndex(
          (tab) =>
            tab instanceof HTMLAnchorElement &&
            tab.textContent?.trim() === label,
        );
        const panels = starlightTabs?.querySelectorAll(
          ':scope > [role="tabpanel"]',
        );
        const newTab = tabs[tabIndexToRestore];
        const newPanel = panels[tabIndexToRestore];
        if (tabIndexToRestore < 1 || !newTab || !newPanel) return;
        tabs[0]?.setAttribute("aria-selected", "false");
        tabs[0]?.setAttribute("tabindex", "-1");
        panels?.[0]?.setAttribute("hidden", "true");
        newTab.removeAttribute("tabindex");
        newTab.setAttribute("aria-selected", "true");
        newPanel.removeAttribute("hidden");
      }
    }
    customElements.define("starlight-tabs-restore", StarlightTabsRestore);
  })();
</script>}

<starlight-tabs data-sync-key={syncKey}>
  {panels && (
    <div class="tablist-wrapper not-content">
      <ul role="tablist">
        {panels.map(({ icon, label, panelId, tabId }, idx) => (
          <li role="presentation" class="tab">
            <a
              role="tab"
              href={"#" + panelId}
              id={tabId}
              aria-selected={idx === 0 ? "true" : "false"}
              tabindex={idx !== 0 ? -1 : 0}
            >
              {icon && <Icon name={icon} />}
              {label}
            </a>
          </li>
        ))}
      </ul>
    </div>
  )}
  <Fragment set:html={html} />
  {isSynced && <starlight-tabs-restore />}
</starlight-tabs>

<style>
  @layer starlight.components {
    starlight-tabs {
      display: block;
    }

    .tablist-wrapper {
      overflow-x: auto;
    }

    [role="tablist"] {
      display: flex;
      list-style: none;
      border-bottom: 2px solid var(--sl-color-gray-5);
      padding: 0;
    }

    .tab {
      display: flex;
    }
    .tab > [role="tab"] {
      --sl-tab-color-border: var(--sl-color-gray-5);
      display: flex;
      align-items: center;
      gap: 0.5rem;
      line-height: var(--sl-line-height-headings);
      padding: 0.275rem 1.25rem;
      text-decoration: none;
      box-shadow: 0 2px 0 var(--sl-tab-color-border);
      color: var(--sl-color-gray-3);
      outline-offset: var(--sl-outline-offset-inside);
      overflow-wrap: initial;
    }
    .tab [role="tab"][aria-selected="true"] {
      --sl-tab-color-border: var(--sl-color-text-accent);
      color: var(--sl-color-white);
      font-weight: 600;
    }

    .tablist-wrapper ~ :global([role="tabpanel"]) {
      margin-top: 1rem;
    }
  }
</style>

<script>
  class StarlightTabs extends HTMLElement {
    // A map of sync keys to all tabs that are synced to that key.
    static #syncedTabs = new Map<string, StarlightTabs[]>();

    tabs: HTMLAnchorElement[];
    panels: HTMLElement[];
    #syncKey: string | undefined;
    // The storage key prefix should be in sync with the one used in the restore script.
    #storageKeyPrefix = "starlight-synced-tabs__";

    constructor() {
      super();
      const tablist = this.querySelector<HTMLUListElement>('[role="tablist"]')!;
      this.tabs = [
        ...tablist.querySelectorAll<HTMLAnchorElement>('[role="tab"]'),
      ];
      this.panels = [
        ...this.querySelectorAll<HTMLElement>(':scope > [role="tabpanel"]'),
      ];
      this.#syncKey = this.dataset.syncKey;

      if (this.#syncKey) {
        const syncedTabs = StarlightTabs.#syncedTabs.get(this.#syncKey) ?? [];
        syncedTabs.push(this);
        StarlightTabs.#syncedTabs.set(this.#syncKey, syncedTabs);
      }

      this.tabs.forEach((tab, i) => {
        // Handle clicks for mouse users
        tab.addEventListener("click", (e) => {
          e.preventDefault();
          const currentTab = tablist.querySelector('[aria-selected="true"]');
          if (e.currentTarget !== currentTab) {
            this.switchTab(e.currentTarget as HTMLAnchorElement, i);
          }
        });

        // Handle keyboard input
        tab.addEventListener("keydown", (e) => {
          const index = this.tabs.indexOf(e.currentTarget as any);
          // Work out which key the user is pressing and
          // Calculate the new tab's index where appropriate
          const nextIndex =
            e.key === "ArrowLeft"
              ? index - 1
              : e.key === "ArrowRight"
                ? index + 1
                : e.key === "Home"
                  ? 0
                  : e.key === "End"
                    ? this.tabs.length - 1
                    : null;
          if (nextIndex === null) return;
          if (this.tabs[nextIndex]) {
            e.preventDefault();
            this.switchTab(this.tabs[nextIndex], nextIndex);
          }
        });
      });
    }

    switchTab(
      newTab: HTMLAnchorElement | null | undefined,
      index: number,
      shouldSync = true,
    ) {
      if (!newTab) return;

      // If tabs should be synced, we store the current position so we can restore it after
      // switching tabs to prevent the page from jumping when the new tab content is of a different
      // height than the previous tab.
      const previousTabsOffset = shouldSync
        ? this.getBoundingClientRect().top
        : 0;

      // Mark all tabs as unselected and hide all tab panels.
      this.tabs.forEach((tab) => {
        tab.setAttribute("aria-selected", "false");
        tab.setAttribute("tabindex", "-1");
      });
      this.panels.forEach((oldPanel) => {
        oldPanel.hidden = true;
      });

      // Show new panel and mark new tab as selected.
      const newPanel = this.panels[index];
      if (newPanel) newPanel.hidden = false;
      // Restore active tab to the default tab order.
      newTab.removeAttribute("tabindex");
      newTab.setAttribute("aria-selected", "true");
      if (shouldSync) {
        newTab.focus();
        StarlightTabs.#syncTabs(this, newTab);
        window.scrollTo({
          top:
            window.scrollY +
            (this.getBoundingClientRect().top - previousTabsOffset),
          behavior: "instant",
        });
      }
    }

    #persistSyncedTabs(label: string) {
      if (!this.#syncKey || typeof localStorage === "undefined") return;
      localStorage.setItem(this.#storageKeyPrefix + this.#syncKey, label);
    }

    static #syncTabs(emitter: StarlightTabs, newTab: HTMLAnchorElement) {
      const syncKey = emitter.#syncKey;
      const label = StarlightTabs.#getTabLabel(newTab);
      if (!syncKey || !label) return;
      const syncedTabs = StarlightTabs.#syncedTabs.get(syncKey);
      if (!syncedTabs) return;

      for (const receiver of syncedTabs) {
        if (receiver === emitter) continue;
        const labelIndex = receiver.tabs.findIndex(
          (tab) => StarlightTabs.#getTabLabel(tab) === label,
        );
        if (labelIndex === -1) continue;
        receiver.switchTab(receiver.tabs[labelIndex], labelIndex, false);
      }

      emitter.#persistSyncedTabs(label);
    }

    static #getTabLabel(tab: HTMLAnchorElement) {
      // `textContent` returns the content of all elements. In the case of a tab with an icon, this
      // could potentially include extra spaces due to the presence of the SVG icon.
      // To sync tabs with the same sync key and label, no matter the presence of an icon, we trim
      // these extra spaces.
      return tab.textContent?.trim();
    }
  }

  customElements.define("starlight-tabs", StarlightTabs);
</script>

`````

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -51,55 +51,61 @@
 const { html, panels } = processPanels(panelHtml, tabInstanceCount)
 ---
 
 {/* Inlined to avoid a flash of invalid active tab. */}
-{shouldRenderSyncedTabsRestoreScript && <script is:inline>
-  ;(() => {
-    class StarlightTabsRestore extends HTMLElement {
-      connectedCallback() {
-        const starlightTabs = this.closest('starlight-tabs')
-        if (!(starlightTabs instanceof HTMLElement) || typeof localStorage === 'undefined') return
-        const syncKey = starlightTabs.dataset.syncKey
-        if (!syncKey) return
-        const label = localStorage.getItem(`starlight-synced-tabs__${syncKey}`)
-        if (!label) return
-        const tabs = [...starlightTabs?.querySelectorAll('[role="tab"]')]
-        const tabIndexToRestore = tabs.findIndex(
-          (tab) => tab instanceof HTMLAnchorElement && tab.textContent?.trim() === label,
-        )
-        const panels = starlightTabs?.querySelectorAll(':scope > [role="tabpanel"]')
-        const newTab = tabs[tabIndexToRestore]
-        const newPanel = panels[tabIndexToRestore]
-        if (tabIndexToRestore < 1 || !newTab || !newPanel) return
-        tabs[0]?.setAttribute('aria-selected', 'false')
-        tabs[0]?.setAttribute('tabindex', '-1')
-        panels?.[0]?.setAttribute('hidden', 'true')
-        newTab.removeAttribute('tabindex')
-        newTab.setAttribute('aria-selected', 'true')
-        newPanel.removeAttribute('hidden')
+{shouldRenderSyncedTabsRestoreScript && (
+  <script is:inline>
+    ;(() => {
+      class StarlightTabsRestore extends HTMLElement {
+        connectedCallback() {
+          const starlightTabs = this.closest('starlight-tabs')
+          if (!(starlightTabs instanceof HTMLElement) || typeof localStorage === 'undefined') return
+          const syncKey = starlightTabs.dataset.syncKey
+          if (!syncKey) return
+          const label = localStorage.getItem(`starlight-synced-tabs__${syncKey}`)
+          if (!label) return
+          const tabs = [...starlightTabs?.querySelectorAll('[role="tab"]')]
+          const tabIndexToRestore = tabs.findIndex(
+            (tab) => tab instanceof HTMLAnchorElement && tab.textContent?.trim() === label,
+          )
+          const panels = starlightTabs?.querySelectorAll(':scope > [role="tabpanel"]')
+          const newTab = tabs[tabIndexToRestore]
+          const newPanel = panels[tabIndexToRestore]
+          if (tabIndexToRestore < 1 || !newTab || !newPanel) return
+          tabs[0]?.setAttribute('aria-selected', 'false')
+          tabs[0]?.setAttribute('tabindex', '-1')
+          panels?.[0]?.setAttribute('hidden', 'true')
+          newTab.removeAttribute('tabindex')
+          newTab.setAttribute('aria-selected', 'true')
+          newPanel.removeAttribute('hidden')
+        }
       }
-    }
-    customElements.define('starlight-tabs-restore', StarlightTabsRestore)
-  })()
-</script>}
+      customElements.define('starlight-tabs-restore', StarlightTabsRestore)
+    })()
+  </script>
+)}
 
 <starlight-tabs data-sync-key={syncKey}>
-  {panels && <div class="tablist-wrapper not-content">
-    <ul role="tablist">
-      {panels.map(({ icon, label, panelId, tabId }, idx) => <li role="presentation" class="tab">
-        <a
-          role="tab"
-          href={'#' + panelId}
-          id={tabId}
-          aria-selected={idx === 0 ? 'true' : 'false'}
-          tabindex={idx !== 0 ? -1 : 0}
-        >
-          {icon && <Icon name={icon} />}
-          {label}
-        </a>
-      </li>)}
-    </ul>
-  </div>}
+  {panels && (
+    <div class="tablist-wrapper not-content">
+      <ul role="tablist">
+        {panels.map(({ icon, label, panelId, tabId }, idx) => (
+          <li role="presentation" class="tab">
+            <a
+              role="tab"
+              href={'#' + panelId}
+              id={tabId}
+              aria-selected={idx === 0 ? 'true' : 'false'}
+              tabindex={idx !== 0 ? -1 : 0}
+            >
+              {icon && <Icon name={icon} />}
+              {label}
+            </a>
+          </li>
+        ))}
+      </ul>
+    </div>
+  )}
   <Fragment set:html={html} />
   {isSynced && <starlight-tabs-restore />}
 </starlight-tabs>
 

`````

### Actual (oxfmt)

`````astro
---
import Icon from './Icon.astro'
import { processPanels } from './tabs-processor'

interface Props {
  syncKey?: string
}

const { syncKey } = Astro.props

// Some tab functionality has to be co-ordinated across multiple instances for each page. To do
// this, we keep track of page-level state in symbol-keyed variables in `Astro.locals`, which is a
// fresh object for each new page. The keys are not typed globally to avoid Starlight users
// getting autocomplete for them and using symbols reduces the risk of potential clashes with
// user-defined variables.
//
// We store data for:
//
// - The number of tabs rendered on the current page, so that each set can have unique IDs.
//
// - Synced tabs, which are persisted across pages using `localStorage`. The script used to restore
// the active tab for a given sync key has a few requirements:
//   - The script should only be included when at least one set of synced tabs is present on the page.
//   - The script should be inlined to avoid a flash of invalid active tab.
//   - The script should only be included once per page.
//
//   The restore script defines a custom element `starlight-tabs-restore` that will be included in
//   each set of synced tabs to restore the active tab based on the persisted value using the
//   `connectedCallback` lifecycle method. To ensure this callback can access all tabs and panels for
//   the current set of tabs, the script should be rendered before the tabs themselves.

const didRenderSyncedTabsRestoreScriptSymbol = Symbol.for('starlight:did-render-synced-tabs-restore-script')
const tabInstanceCountSymbol = Symbol.for('starlight:tab-instance-count')

const locals = Astro.locals as App.Locals & {
  [didRenderSyncedTabsRestoreScriptSymbol]?: boolean
  [tabInstanceCountSymbol]?: number
}

const isSynced = syncKey !== undefined
const shouldRenderSyncedTabsRestoreScript = isSynced && locals[didRenderSyncedTabsRestoreScriptSymbol] !== true

if (isSynced) {
  locals[didRenderSyncedTabsRestoreScriptSymbol] = true
}

locals[tabInstanceCountSymbol] ??= 0
const tabInstanceCount = locals[tabInstanceCountSymbol]++

const panelHtml = await Astro.slots.render('default')
const { html, panels } = processPanels(panelHtml, tabInstanceCount)
---

{/* Inlined to avoid a flash of invalid active tab. */}
{shouldRenderSyncedTabsRestoreScript && (
  <script is:inline>
    ;(() => {
      class StarlightTabsRestore extends HTMLElement {
        connectedCallback() {
          const starlightTabs = this.closest('starlight-tabs')
          if (!(starlightTabs instanceof HTMLElement) || typeof localStorage === 'undefined') return
          const syncKey = starlightTabs.dataset.syncKey
          if (!syncKey) return
          const label = localStorage.getItem(`starlight-synced-tabs__${syncKey}`)
          if (!label) return
          const tabs = [...starlightTabs?.querySelectorAll('[role="tab"]')]
          const tabIndexToRestore = tabs.findIndex(
            (tab) => tab instanceof HTMLAnchorElement && tab.textContent?.trim() === label,
          )
          const panels = starlightTabs?.querySelectorAll(':scope > [role="tabpanel"]')
          const newTab = tabs[tabIndexToRestore]
          const newPanel = panels[tabIndexToRestore]
          if (tabIndexToRestore < 1 || !newTab || !newPanel) return
          tabs[0]?.setAttribute('aria-selected', 'false')
          tabs[0]?.setAttribute('tabindex', '-1')
          panels?.[0]?.setAttribute('hidden', 'true')
          newTab.removeAttribute('tabindex')
          newTab.setAttribute('aria-selected', 'true')
          newPanel.removeAttribute('hidden')
        }
      }
      customElements.define('starlight-tabs-restore', StarlightTabsRestore)
    })()
  </script>
)}

<starlight-tabs data-sync-key={syncKey}>
  {panels && (
    <div class="tablist-wrapper not-content">
      <ul role="tablist">
        {panels.map(({ icon, label, panelId, tabId }, idx) => (
          <li role="presentation" class="tab">
            <a
              role="tab"
              href={'#' + panelId}
              id={tabId}
              aria-selected={idx === 0 ? 'true' : 'false'}
              tabindex={idx !== 0 ? -1 : 0}
            >
              {icon && <Icon name={icon} />}
              {label}
            </a>
          </li>
        ))}
      </ul>
    </div>
  )}
  <Fragment set:html={html} />
  {isSynced && <starlight-tabs-restore />}
</starlight-tabs>

<style>
  @layer starlight.components {
    starlight-tabs {
      display: block;
    }

    .tablist-wrapper {
      overflow-x: auto;
    }

    [role='tablist'] {
      display: flex;
      list-style: none;
      border-bottom: 2px solid var(--sl-color-gray-5);
      padding: 0;
    }

    .tab {
      display: flex;
    }
    .tab > [role='tab'] {
      --sl-tab-color-border: var(--sl-color-gray-5);
      display: flex;
      align-items: center;
      gap: 0.5rem;
      line-height: var(--sl-line-height-headings);
      padding: 0.275rem 1.25rem;
      text-decoration: none;
      box-shadow: 0 2px 0 var(--sl-tab-color-border);
      color: var(--sl-color-gray-3);
      outline-offset: var(--sl-outline-offset-inside);
      overflow-wrap: initial;
    }
    .tab [role='tab'][aria-selected='true'] {
      --sl-tab-color-border: var(--sl-color-text-accent);
      color: var(--sl-color-white);
      font-weight: 600;
    }

    .tablist-wrapper ~ :global([role='tabpanel']) {
      margin-top: 1rem;
    }
  }
</style>

<script>
  class StarlightTabs extends HTMLElement {
    // A map of sync keys to all tabs that are synced to that key.
    static #syncedTabs = new Map<string, StarlightTabs[]>()

    tabs: HTMLAnchorElement[]
    panels: HTMLElement[]
    #syncKey: string | undefined
    // The storage key prefix should be in sync with the one used in the restore script.
    #storageKeyPrefix = 'starlight-synced-tabs__'

    constructor() {
      super()
      const tablist = this.querySelector<HTMLUListElement>('[role="tablist"]')!
      this.tabs = [...tablist.querySelectorAll<HTMLAnchorElement>('[role="tab"]')]
      this.panels = [...this.querySelectorAll<HTMLElement>(':scope > [role="tabpanel"]')]
      this.#syncKey = this.dataset.syncKey

      if (this.#syncKey) {
        const syncedTabs = StarlightTabs.#syncedTabs.get(this.#syncKey) ?? []
        syncedTabs.push(this)
        StarlightTabs.#syncedTabs.set(this.#syncKey, syncedTabs)
      }

      this.tabs.forEach((tab, i) => {
        // Handle clicks for mouse users
        tab.addEventListener('click', (e) => {
          e.preventDefault()
          const currentTab = tablist.querySelector('[aria-selected="true"]')
          if (e.currentTarget !== currentTab) {
            this.switchTab(e.currentTarget as HTMLAnchorElement, i)
          }
        })

        // Handle keyboard input
        tab.addEventListener('keydown', (e) => {
          const index = this.tabs.indexOf(e.currentTarget as any)
          // Work out which key the user is pressing and
          // Calculate the new tab's index where appropriate
          const nextIndex =
            e.key === 'ArrowLeft'
              ? index - 1
              : e.key === 'ArrowRight'
                ? index + 1
                : e.key === 'Home'
                  ? 0
                  : e.key === 'End'
                    ? this.tabs.length - 1
                    : null
          if (nextIndex === null) return
          if (this.tabs[nextIndex]) {
            e.preventDefault()
            this.switchTab(this.tabs[nextIndex], nextIndex)
          }
        })
      })
    }

    switchTab(newTab: HTMLAnchorElement | null | undefined, index: number, shouldSync = true) {
      if (!newTab) return

      // If tabs should be synced, we store the current position so we can restore it after
      // switching tabs to prevent the page from jumping when the new tab content is of a different
      // height than the previous tab.
      const previousTabsOffset = shouldSync ? this.getBoundingClientRect().top : 0

      // Mark all tabs as unselected and hide all tab panels.
      this.tabs.forEach((tab) => {
        tab.setAttribute('aria-selected', 'false')
        tab.setAttribute('tabindex', '-1')
      })
      this.panels.forEach((oldPanel) => {
        oldPanel.hidden = true
      })

      // Show new panel and mark new tab as selected.
      const newPanel = this.panels[index]
      if (newPanel) newPanel.hidden = false
      // Restore active tab to the default tab order.
      newTab.removeAttribute('tabindex')
      newTab.setAttribute('aria-selected', 'true')
      if (shouldSync) {
        newTab.focus()
        StarlightTabs.#syncTabs(this, newTab)
        window.scrollTo({
          top: window.scrollY + (this.getBoundingClientRect().top - previousTabsOffset),
          behavior: 'instant',
        })
      }
    }

    #persistSyncedTabs(label: string) {
      if (!this.#syncKey || typeof localStorage === 'undefined') return
      localStorage.setItem(this.#storageKeyPrefix + this.#syncKey, label)
    }

    static #syncTabs(emitter: StarlightTabs, newTab: HTMLAnchorElement) {
      const syncKey = emitter.#syncKey
      const label = StarlightTabs.#getTabLabel(newTab)
      if (!syncKey || !label) return
      const syncedTabs = StarlightTabs.#syncedTabs.get(syncKey)
      if (!syncedTabs) return

      for (const receiver of syncedTabs) {
        if (receiver === emitter) continue
        const labelIndex = receiver.tabs.findIndex((tab) => StarlightTabs.#getTabLabel(tab) === label)
        if (labelIndex === -1) continue
        receiver.switchTab(receiver.tabs[labelIndex], labelIndex, false)
      }

      emitter.#persistSyncedTabs(label)
    }

    static #getTabLabel(tab: HTMLAnchorElement) {
      // `textContent` returns the content of all elements. In the case of a tab with an icon, this
      // could potentially include extra spaces due to the presence of the SVG icon.
      // To sync tabs with the same sync key and label, no matter the presence of an icon, we trim
      // these extra spaces.
      return tab.textContent?.trim()
    }
  }

  customElements.define('starlight-tabs', StarlightTabs)
</script>

`````

### Expected (prettier)

`````astro
---
import Icon from './Icon.astro'
import { processPanels } from './tabs-processor'

interface Props {
  syncKey?: string
}

const { syncKey } = Astro.props

// Some tab functionality has to be co-ordinated across multiple instances for each page. To do
// this, we keep track of page-level state in symbol-keyed variables in `Astro.locals`, which is a
// fresh object for each new page. The keys are not typed globally to avoid Starlight users
// getting autocomplete for them and using symbols reduces the risk of potential clashes with
// user-defined variables.
//
// We store data for:
//
// - The number of tabs rendered on the current page, so that each set can have unique IDs.
//
// - Synced tabs, which are persisted across pages using `localStorage`. The script used to restore
// the active tab for a given sync key has a few requirements:
//   - The script should only be included when at least one set of synced tabs is present on the page.
//   - The script should be inlined to avoid a flash of invalid active tab.
//   - The script should only be included once per page.
//
//   The restore script defines a custom element `starlight-tabs-restore` that will be included in
//   each set of synced tabs to restore the active tab based on the persisted value using the
//   `connectedCallback` lifecycle method. To ensure this callback can access all tabs and panels for
//   the current set of tabs, the script should be rendered before the tabs themselves.

const didRenderSyncedTabsRestoreScriptSymbol = Symbol.for('starlight:did-render-synced-tabs-restore-script')
const tabInstanceCountSymbol = Symbol.for('starlight:tab-instance-count')

const locals = Astro.locals as App.Locals & {
  [didRenderSyncedTabsRestoreScriptSymbol]?: boolean
  [tabInstanceCountSymbol]?: number
}

const isSynced = syncKey !== undefined
const shouldRenderSyncedTabsRestoreScript = isSynced && locals[didRenderSyncedTabsRestoreScriptSymbol] !== true

if (isSynced) {
  locals[didRenderSyncedTabsRestoreScriptSymbol] = true
}

locals[tabInstanceCountSymbol] ??= 0
const tabInstanceCount = locals[tabInstanceCountSymbol]++

const panelHtml = await Astro.slots.render('default')
const { html, panels } = processPanels(panelHtml, tabInstanceCount)
---

{/* Inlined to avoid a flash of invalid active tab. */}
{shouldRenderSyncedTabsRestoreScript && <script is:inline>
  ;(() => {
    class StarlightTabsRestore extends HTMLElement {
      connectedCallback() {
        const starlightTabs = this.closest('starlight-tabs')
        if (!(starlightTabs instanceof HTMLElement) || typeof localStorage === 'undefined') return
        const syncKey = starlightTabs.dataset.syncKey
        if (!syncKey) return
        const label = localStorage.getItem(`starlight-synced-tabs__${syncKey}`)
        if (!label) return
        const tabs = [...starlightTabs?.querySelectorAll('[role="tab"]')]
        const tabIndexToRestore = tabs.findIndex(
          (tab) => tab instanceof HTMLAnchorElement && tab.textContent?.trim() === label,
        )
        const panels = starlightTabs?.querySelectorAll(':scope > [role="tabpanel"]')
        const newTab = tabs[tabIndexToRestore]
        const newPanel = panels[tabIndexToRestore]
        if (tabIndexToRestore < 1 || !newTab || !newPanel) return
        tabs[0]?.setAttribute('aria-selected', 'false')
        tabs[0]?.setAttribute('tabindex', '-1')
        panels?.[0]?.setAttribute('hidden', 'true')
        newTab.removeAttribute('tabindex')
        newTab.setAttribute('aria-selected', 'true')
        newPanel.removeAttribute('hidden')
      }
    }
    customElements.define('starlight-tabs-restore', StarlightTabsRestore)
  })()
</script>}

<starlight-tabs data-sync-key={syncKey}>
  {panels && <div class="tablist-wrapper not-content">
    <ul role="tablist">
      {panels.map(({ icon, label, panelId, tabId }, idx) => <li role="presentation" class="tab">
        <a
          role="tab"
          href={'#' + panelId}
          id={tabId}
          aria-selected={idx === 0 ? 'true' : 'false'}
          tabindex={idx !== 0 ? -1 : 0}
        >
          {icon && <Icon name={icon} />}
          {label}
        </a>
      </li>)}
    </ul>
  </div>}
  <Fragment set:html={html} />
  {isSynced && <starlight-tabs-restore />}
</starlight-tabs>

<style>
  @layer starlight.components {
    starlight-tabs {
      display: block;
    }

    .tablist-wrapper {
      overflow-x: auto;
    }

    [role='tablist'] {
      display: flex;
      list-style: none;
      border-bottom: 2px solid var(--sl-color-gray-5);
      padding: 0;
    }

    .tab {
      display: flex;
    }
    .tab > [role='tab'] {
      --sl-tab-color-border: var(--sl-color-gray-5);
      display: flex;
      align-items: center;
      gap: 0.5rem;
      line-height: var(--sl-line-height-headings);
      padding: 0.275rem 1.25rem;
      text-decoration: none;
      box-shadow: 0 2px 0 var(--sl-tab-color-border);
      color: var(--sl-color-gray-3);
      outline-offset: var(--sl-outline-offset-inside);
      overflow-wrap: initial;
    }
    .tab [role='tab'][aria-selected='true'] {
      --sl-tab-color-border: var(--sl-color-text-accent);
      color: var(--sl-color-white);
      font-weight: 600;
    }

    .tablist-wrapper ~ :global([role='tabpanel']) {
      margin-top: 1rem;
    }
  }
</style>

<script>
  class StarlightTabs extends HTMLElement {
    // A map of sync keys to all tabs that are synced to that key.
    static #syncedTabs = new Map<string, StarlightTabs[]>()

    tabs: HTMLAnchorElement[]
    panels: HTMLElement[]
    #syncKey: string | undefined
    // The storage key prefix should be in sync with the one used in the restore script.
    #storageKeyPrefix = 'starlight-synced-tabs__'

    constructor() {
      super()
      const tablist = this.querySelector<HTMLUListElement>('[role="tablist"]')!
      this.tabs = [...tablist.querySelectorAll<HTMLAnchorElement>('[role="tab"]')]
      this.panels = [...this.querySelectorAll<HTMLElement>(':scope > [role="tabpanel"]')]
      this.#syncKey = this.dataset.syncKey

      if (this.#syncKey) {
        const syncedTabs = StarlightTabs.#syncedTabs.get(this.#syncKey) ?? []
        syncedTabs.push(this)
        StarlightTabs.#syncedTabs.set(this.#syncKey, syncedTabs)
      }

      this.tabs.forEach((tab, i) => {
        // Handle clicks for mouse users
        tab.addEventListener('click', (e) => {
          e.preventDefault()
          const currentTab = tablist.querySelector('[aria-selected="true"]')
          if (e.currentTarget !== currentTab) {
            this.switchTab(e.currentTarget as HTMLAnchorElement, i)
          }
        })

        // Handle keyboard input
        tab.addEventListener('keydown', (e) => {
          const index = this.tabs.indexOf(e.currentTarget as any)
          // Work out which key the user is pressing and
          // Calculate the new tab's index where appropriate
          const nextIndex =
            e.key === 'ArrowLeft'
              ? index - 1
              : e.key === 'ArrowRight'
                ? index + 1
                : e.key === 'Home'
                  ? 0
                  : e.key === 'End'
                    ? this.tabs.length - 1
                    : null
          if (nextIndex === null) return
          if (this.tabs[nextIndex]) {
            e.preventDefault()
            this.switchTab(this.tabs[nextIndex], nextIndex)
          }
        })
      })
    }

    switchTab(newTab: HTMLAnchorElement | null | undefined, index: number, shouldSync = true) {
      if (!newTab) return

      // If tabs should be synced, we store the current position so we can restore it after
      // switching tabs to prevent the page from jumping when the new tab content is of a different
      // height than the previous tab.
      const previousTabsOffset = shouldSync ? this.getBoundingClientRect().top : 0

      // Mark all tabs as unselected and hide all tab panels.
      this.tabs.forEach((tab) => {
        tab.setAttribute('aria-selected', 'false')
        tab.setAttribute('tabindex', '-1')
      })
      this.panels.forEach((oldPanel) => {
        oldPanel.hidden = true
      })

      // Show new panel and mark new tab as selected.
      const newPanel = this.panels[index]
      if (newPanel) newPanel.hidden = false
      // Restore active tab to the default tab order.
      newTab.removeAttribute('tabindex')
      newTab.setAttribute('aria-selected', 'true')
      if (shouldSync) {
        newTab.focus()
        StarlightTabs.#syncTabs(this, newTab)
        window.scrollTo({
          top: window.scrollY + (this.getBoundingClientRect().top - previousTabsOffset),
          behavior: 'instant',
        })
      }
    }

    #persistSyncedTabs(label: string) {
      if (!this.#syncKey || typeof localStorage === 'undefined') return
      localStorage.setItem(this.#storageKeyPrefix + this.#syncKey, label)
    }

    static #syncTabs(emitter: StarlightTabs, newTab: HTMLAnchorElement) {
      const syncKey = emitter.#syncKey
      const label = StarlightTabs.#getTabLabel(newTab)
      if (!syncKey || !label) return
      const syncedTabs = StarlightTabs.#syncedTabs.get(syncKey)
      if (!syncedTabs) return

      for (const receiver of syncedTabs) {
        if (receiver === emitter) continue
        const labelIndex = receiver.tabs.findIndex((tab) => StarlightTabs.#getTabLabel(tab) === label)
        if (labelIndex === -1) continue
        receiver.switchTab(receiver.tabs[labelIndex], labelIndex, false)
      }

      emitter.#persistSyncedTabs(label)
    }

    static #getTabLabel(tab: HTMLAnchorElement) {
      // `textContent` returns the content of all elements. In the case of a tab with an icon, this
      // could potentially include extra spaces due to the presence of the SVG icon.
      // To sync tabs with the same sync key and label, no matter the presence of an icon, we trim
      // these extra spaces.
      return tab.textContent?.trim()
    }
  }

  customElements.define('starlight-tabs', StarlightTabs)
</script>

`````
