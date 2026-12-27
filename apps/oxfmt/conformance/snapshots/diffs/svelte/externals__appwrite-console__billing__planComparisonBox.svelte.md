# externals/appwrite-console/billing/planComparisonBox.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -62,52 +62,59 @@
   {#if planHasGroup(selectedTab, BillingPlanGroup.Starter)}
     {#if downgrade}
       <ul class="u-margin-block-start-8 list u-gap-4 u-small">
         <li class="list-item u-gap-4 u-cross-center">
-          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"
+          <span
+            class="icon-arrow-down u-color-text-danger"
+            aria-hidden="true"
           ></span>
           <span class="text">
             Limited to {currentPlan.databases}
-            {pluralize(currentPlan.databases, "Database")}, {currentPlan.buckets}
-            {pluralize(currentPlan.buckets, "Bucket")}, {currentPlan.functions}
+            {pluralize(currentPlan.databases, "Database")},
+            {currentPlan.buckets} {pluralize(currentPlan.buckets, "Bucket")},
+            {currentPlan.functions}
             {pluralize(currentPlan.functions, "Function")} per project
           </span>
         </li>
         <li class="list-item u-gap-4 u-cross-center">
-          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"
+          <span
+            class="icon-arrow-down u-color-text-danger"
+            aria-hidden="true"
           ></span>
-          <span class="text"> Limited to 1 organization member </span>
+          <span class="text">Limited to 1 organization member</span>
         </li>
         <li class="list-item u-gap-4 u-cross-center">
-          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"
+          <span
+            class="icon-arrow-down u-color-text-danger"
+            aria-hidden="true"
           ></span>
-          <span class="text">
-            {currentPlan.bandwidth}GB bandwidth
-          </span>
+          <span class="text">{currentPlan.bandwidth}GB bandwidth</span>
         </li>
         <li class="list-item u-gap-4 u-cross-center">
-          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"
+          <span
+            class="icon-arrow-down u-color-text-danger"
+            aria-hidden="true"
           ></span>
-          <span class="text">
-            {currentPlan.storage}GB storage
-          </span>
+          <span class="text">{currentPlan.storage}GB storage</span>
         </li>
         <li class="list-item u-gap-4 u-cross-center">
-          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"
+          <span
+            class="icon-arrow-down u-color-text-danger"
+            aria-hidden="true"
           ></span>
           <span class="text">
             {formatNum(currentPlan.executions)} executions
           </span>
         </li>
         {#if currentPlan.domains > 0}
           <li class="list-item u-gap-4 u-cross-center">
-            <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"
+            <span
+              class="icon-arrow-down u-color-text-danger"
+              aria-hidden="true"
             ></span>
             <span class="text">
-              Limited to {currentPlan.domains} custom {pluralize(
-                currentPlan.domains,
-                "domain",
-              )}
+              Limited to {currentPlan.domains} custom
+              {pluralize(currentPlan.domains, "domain")}
               per project
             </span>
           </li>
         {/if}
@@ -120,23 +127,15 @@
           {pluralize(currentPlan.buckets, "Bucket")}, {currentPlan.functions}
           {pluralize(currentPlan.functions, "Function")} per project
         </li>
         <li>Limited to 1 organization member</li>
-        <li>
-          Limited to {currentPlan.bandwidth}GB bandwidth
-        </li>
-        <li>
-          Limited to {currentPlan.storage}GB storage
-        </li>
-        <li>
-          Limited to {formatNum(currentPlan.executions)} executions
-        </li>
+        <li>Limited to {currentPlan.bandwidth}GB bandwidth</li>
+        <li>Limited to {currentPlan.storage}GB storage</li>
+        <li>Limited to {formatNum(currentPlan.executions)} executions</li>
         {#if currentPlan.domains > 0}
           <li>
-            Limited to {currentPlan.domains} custom {pluralize(
-              currentPlan.domains,
-              "domain",
-            )} per project
+            Limited to {currentPlan.domains} custom
+            {pluralize(currentPlan.domains, "domain")} per project
           </li>
         {:else}
           <li>Unlimited custom domains</li>
         {/if}

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { page } from "$app/state";
  import { formatNum } from "$lib/helpers/string";
  import { BillingPlanGroup, type Models } from "@appwrite.io/console";
  import { Card, Layout, Tabs, Typography } from "@appwrite.io/pink-svelte";
  import {
    getBasePlanFromGroup,
    planHasGroup,
    plansInfo,
  } from "$lib/stores/billing";

  let {
    downgrade = false,
  }: {
    downgrade?: boolean;
  } = $props();

  let selectedTab: string = $state(
    getBasePlanFromGroup(BillingPlanGroup.Starter).$id,
  );

  const currentPlan: Models.BillingPlan = $derived($plansInfo.get(selectedTab));
  const visiblePlans: Array<Models.BillingPlan> = $derived.by(() => {
    return page.data.plans.plans.filter(
      (plan: Models.BillingPlan) => plan.group !== BillingPlanGroup.Scale,
    );
  });

  const uniquePlans: Array<Models.BillingPlan> = $derived.by(() => {
    const map = new Map(visiblePlans.map((p) => [p.group ?? p.$id, p]));

    return [...map.values()];
  });

  function pluralize(count: number, singular: string, plural?: string) {
    if (count === 1) return singular;
    return plural ?? `${singular}s`;
  }
</script>

<Card.Base>
  <Layout.Stack>
    <Tabs.Root stretch let:root>
      {#each uniquePlans as plan}
        <Tabs.Item.Button
          {root}
          active={selectedTab === plan.$id}
          on:click={() => (selectedTab = plan.$id)}
        >
          {plan.name}
        </Tabs.Item.Button>
      {/each}
    </Tabs.Root>

    <Typography.Text variant="m-600">{currentPlan.name} plan</Typography.Text>

    {@render appwritePlanView()}
  </Layout.Stack>
</Card.Base>

{#snippet appwritePlanView()}
  {#if planHasGroup(selectedTab, BillingPlanGroup.Starter)}
    {#if downgrade}
      <ul class="u-margin-block-start-8 list u-gap-4 u-small">
        <li class="list-item u-gap-4 u-cross-center">
          <span
            class="icon-arrow-down u-color-text-danger"
            aria-hidden="true"
          ></span>
          <span class="text">
            Limited to {currentPlan.databases}
            {pluralize(currentPlan.databases, "Database")},
            {currentPlan.buckets} {pluralize(currentPlan.buckets, "Bucket")},
            {currentPlan.functions}
            {pluralize(currentPlan.functions, "Function")} per project
          </span>
        </li>
        <li class="list-item u-gap-4 u-cross-center">
          <span
            class="icon-arrow-down u-color-text-danger"
            aria-hidden="true"
          ></span>
          <span class="text">Limited to 1 organization member</span>
        </li>
        <li class="list-item u-gap-4 u-cross-center">
          <span
            class="icon-arrow-down u-color-text-danger"
            aria-hidden="true"
          ></span>
          <span class="text">{currentPlan.bandwidth}GB bandwidth</span>
        </li>
        <li class="list-item u-gap-4 u-cross-center">
          <span
            class="icon-arrow-down u-color-text-danger"
            aria-hidden="true"
          ></span>
          <span class="text">{currentPlan.storage}GB storage</span>
        </li>
        <li class="list-item u-gap-4 u-cross-center">
          <span
            class="icon-arrow-down u-color-text-danger"
            aria-hidden="true"
          ></span>
          <span class="text">
            {formatNum(currentPlan.executions)} executions
          </span>
        </li>
        {#if currentPlan.domains > 0}
          <li class="list-item u-gap-4 u-cross-center">
            <span
              class="icon-arrow-down u-color-text-danger"
              aria-hidden="true"
            ></span>
            <span class="text">
              Limited to {currentPlan.domains} custom
              {pluralize(currentPlan.domains, "domain")}
              per project
            </span>
          </li>
        {/if}
      </ul>
    {:else}
      <ul class="un-order-list">
        <li>
          Limited to {currentPlan.databases}
          {pluralize(currentPlan.databases, "Database")}, {currentPlan.buckets}
          {pluralize(currentPlan.buckets, "Bucket")}, {currentPlan.functions}
          {pluralize(currentPlan.functions, "Function")} per project
        </li>
        <li>Limited to 1 organization member</li>
        <li>Limited to {currentPlan.bandwidth}GB bandwidth</li>
        <li>Limited to {currentPlan.storage}GB storage</li>
        <li>Limited to {formatNum(currentPlan.executions)} executions</li>
        {#if currentPlan.domains > 0}
          <li>
            Limited to {currentPlan.domains} custom
            {pluralize(currentPlan.domains, "domain")} per project
          </li>
        {:else}
          <li>Unlimited custom domains</li>
        {/if}
      </ul>
    {/if}
  {:else if planHasGroup(selectedTab, BillingPlanGroup.Pro)}
    <Typography.Text>Everything in the Free plan, plus:</Typography.Text>
    <ul class="un-order-list">
      <li>Unlimited databases, buckets, functions, and custom domains</li>
      <li>Unlimited seats</li>
      <li>{currentPlan.bandwidth}GB bandwidth</li>
      <li>{currentPlan.storage}GB storage</li>
      <li>{formatNum(currentPlan.executions)} executions</li>
      <li>Email support</li>
    </ul>
  {:else if planHasGroup(selectedTab, BillingPlanGroup.Scale)}
    <Typography.Text>Everything in the Pro plan, plus:</Typography.Text>
    <ul class="un-order-list">
      <li>Unlimited seats</li>
      <li>Organization roles</li>
      <li>SOC-2, HIPAA compliance</li>
      <li>SSO <span class="inline-tag">Coming soon</span></li>
      <li>Priority support</li>
    </ul>
  {/if}
{/snippet}

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { page } from "$app/state";
  import { formatNum } from "$lib/helpers/string";
  import { BillingPlanGroup, type Models } from "@appwrite.io/console";
  import { Card, Layout, Tabs, Typography } from "@appwrite.io/pink-svelte";
  import {
    getBasePlanFromGroup,
    planHasGroup,
    plansInfo,
  } from "$lib/stores/billing";

  let {
    downgrade = false,
  }: {
    downgrade?: boolean;
  } = $props();

  let selectedTab: string = $state(
    getBasePlanFromGroup(BillingPlanGroup.Starter).$id,
  );

  const currentPlan: Models.BillingPlan = $derived($plansInfo.get(selectedTab));
  const visiblePlans: Array<Models.BillingPlan> = $derived.by(() => {
    return page.data.plans.plans.filter(
      (plan: Models.BillingPlan) => plan.group !== BillingPlanGroup.Scale,
    );
  });

  const uniquePlans: Array<Models.BillingPlan> = $derived.by(() => {
    const map = new Map(visiblePlans.map((p) => [p.group ?? p.$id, p]));

    return [...map.values()];
  });

  function pluralize(count: number, singular: string, plural?: string) {
    if (count === 1) return singular;
    return plural ?? `${singular}s`;
  }
</script>

<Card.Base>
  <Layout.Stack>
    <Tabs.Root stretch let:root>
      {#each uniquePlans as plan}
        <Tabs.Item.Button
          {root}
          active={selectedTab === plan.$id}
          on:click={() => (selectedTab = plan.$id)}
        >
          {plan.name}
        </Tabs.Item.Button>
      {/each}
    </Tabs.Root>

    <Typography.Text variant="m-600">{currentPlan.name} plan</Typography.Text>

    {@render appwritePlanView()}
  </Layout.Stack>
</Card.Base>

{#snippet appwritePlanView()}
  {#if planHasGroup(selectedTab, BillingPlanGroup.Starter)}
    {#if downgrade}
      <ul class="u-margin-block-start-8 list u-gap-4 u-small">
        <li class="list-item u-gap-4 u-cross-center">
          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"
          ></span>
          <span class="text">
            Limited to {currentPlan.databases}
            {pluralize(currentPlan.databases, "Database")}, {currentPlan.buckets}
            {pluralize(currentPlan.buckets, "Bucket")}, {currentPlan.functions}
            {pluralize(currentPlan.functions, "Function")} per project
          </span>
        </li>
        <li class="list-item u-gap-4 u-cross-center">
          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"
          ></span>
          <span class="text"> Limited to 1 organization member </span>
        </li>
        <li class="list-item u-gap-4 u-cross-center">
          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"
          ></span>
          <span class="text">
            {currentPlan.bandwidth}GB bandwidth
          </span>
        </li>
        <li class="list-item u-gap-4 u-cross-center">
          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"
          ></span>
          <span class="text">
            {currentPlan.storage}GB storage
          </span>
        </li>
        <li class="list-item u-gap-4 u-cross-center">
          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"
          ></span>
          <span class="text">
            {formatNum(currentPlan.executions)} executions
          </span>
        </li>
        {#if currentPlan.domains > 0}
          <li class="list-item u-gap-4 u-cross-center">
            <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"
            ></span>
            <span class="text">
              Limited to {currentPlan.domains} custom {pluralize(
                currentPlan.domains,
                "domain",
              )}
              per project
            </span>
          </li>
        {/if}
      </ul>
    {:else}
      <ul class="un-order-list">
        <li>
          Limited to {currentPlan.databases}
          {pluralize(currentPlan.databases, "Database")}, {currentPlan.buckets}
          {pluralize(currentPlan.buckets, "Bucket")}, {currentPlan.functions}
          {pluralize(currentPlan.functions, "Function")} per project
        </li>
        <li>Limited to 1 organization member</li>
        <li>
          Limited to {currentPlan.bandwidth}GB bandwidth
        </li>
        <li>
          Limited to {currentPlan.storage}GB storage
        </li>
        <li>
          Limited to {formatNum(currentPlan.executions)} executions
        </li>
        {#if currentPlan.domains > 0}
          <li>
            Limited to {currentPlan.domains} custom {pluralize(
              currentPlan.domains,
              "domain",
            )} per project
          </li>
        {:else}
          <li>Unlimited custom domains</li>
        {/if}
      </ul>
    {/if}
  {:else if planHasGroup(selectedTab, BillingPlanGroup.Pro)}
    <Typography.Text>Everything in the Free plan, plus:</Typography.Text>
    <ul class="un-order-list">
      <li>Unlimited databases, buckets, functions, and custom domains</li>
      <li>Unlimited seats</li>
      <li>{currentPlan.bandwidth}GB bandwidth</li>
      <li>{currentPlan.storage}GB storage</li>
      <li>{formatNum(currentPlan.executions)} executions</li>
      <li>Email support</li>
    </ul>
  {:else if planHasGroup(selectedTab, BillingPlanGroup.Scale)}
    <Typography.Text>Everything in the Pro plan, plus:</Typography.Text>
    <ul class="un-order-list">
      <li>Unlimited seats</li>
      <li>Organization roles</li>
      <li>SOC-2, HIPAA compliance</li>
      <li>SSO <span class="inline-tag">Coming soon</span></li>
      <li>Priority support</li>
    </ul>
  {/if}
{/snippet}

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
@@ -52,10 +52,9 @@
       <ul class="u-margin-block-start-8 list u-gap-4 u-small">
         <li class="list-item u-gap-4 u-cross-center">
           <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"></span>
           <span class="text">
-            Limited to {currentPlan.databases}
-            {pluralize(currentPlan.databases, 'Database')}, {currentPlan.buckets}
+            Limited to {currentPlan.databases} {pluralize(currentPlan.databases, 'Database')}, {currentPlan.buckets}
             {pluralize(currentPlan.buckets, 'Bucket')}, {currentPlan.functions}
             {pluralize(currentPlan.functions, 'Function')} per project
           </span>
         </li>
@@ -64,23 +63,17 @@
           <span class="text">Limited to 1 organization member</span>
         </li>
         <li class="list-item u-gap-4 u-cross-center">
           <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"></span>
-          <span class="text">
-            {currentPlan.bandwidth}GB bandwidth
-          </span>
+          <span class="text">{currentPlan.bandwidth}GB bandwidth</span>
         </li>
         <li class="list-item u-gap-4 u-cross-center">
           <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"></span>
-          <span class="text">
-            {currentPlan.storage}GB storage
-          </span>
+          <span class="text">{currentPlan.storage}GB storage</span>
         </li>
         <li class="list-item u-gap-4 u-cross-center">
           <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"></span>
-          <span class="text">
-            {formatNum(currentPlan.executions)} executions
-          </span>
+          <span class="text">{formatNum(currentPlan.executions)} executions</span>
         </li>
         {#if currentPlan.domains > 0}
           <li class="list-item u-gap-4 u-cross-center">
             <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"></span>
@@ -93,27 +86,18 @@
       </ul>
     {:else}
       <ul class="un-order-list">
         <li>
-          Limited to {currentPlan.databases}
-          {pluralize(currentPlan.databases, 'Database')}, {currentPlan.buckets}
+          Limited to {currentPlan.databases} {pluralize(currentPlan.databases, 'Database')}, {currentPlan.buckets}
           {pluralize(currentPlan.buckets, 'Bucket')}, {currentPlan.functions}
           {pluralize(currentPlan.functions, 'Function')} per project
         </li>
         <li>Limited to 1 organization member</li>
-        <li>
-          Limited to {currentPlan.bandwidth}GB bandwidth
-        </li>
-        <li>
-          Limited to {currentPlan.storage}GB storage
-        </li>
-        <li>
-          Limited to {formatNum(currentPlan.executions)} executions
-        </li>
+        <li>Limited to {currentPlan.bandwidth}GB bandwidth</li>
+        <li>Limited to {currentPlan.storage}GB storage</li>
+        <li>Limited to {formatNum(currentPlan.executions)} executions</li>
         {#if currentPlan.domains > 0}
-          <li>
-            Limited to {currentPlan.domains} custom {pluralize(currentPlan.domains, 'domain')} per project
-          </li>
+          <li>Limited to {currentPlan.domains} custom {pluralize(currentPlan.domains, 'domain')} per project</li>
         {:else}
           <li>Unlimited custom domains</li>
         {/if}
       </ul>
@@ -134,9 +118,10 @@
       <li>Unlimited seats</li>
       <li>Organization roles</li>
       <li>SOC-2, HIPAA compliance</li>
       <li>
-        SSO <span class="inline-tag">Coming soon</span>
+        SSO
+        <span class="inline-tag">Coming soon</span>
       </li>
       <li>Priority support</li>
     </ul>
   {/if}

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { page } from '$app/state';
  import { formatNum } from '$lib/helpers/string';
  import { BillingPlanGroup, type Models } from '@appwrite.io/console';
  import { Card, Layout, Tabs, Typography } from '@appwrite.io/pink-svelte';
  import { getBasePlanFromGroup, planHasGroup, plansInfo } from '$lib/stores/billing';

  let {
    downgrade = false,
  }: {
    downgrade?: boolean;
  } = $props();

  let selectedTab: string = $state(getBasePlanFromGroup(BillingPlanGroup.Starter).$id);

  const currentPlan: Models.BillingPlan = $derived($plansInfo.get(selectedTab));
  const visiblePlans: Array<Models.BillingPlan> = $derived.by(() => {
    return page.data.plans.plans.filter((plan: Models.BillingPlan) => plan.group !== BillingPlanGroup.Scale);
  });

  const uniquePlans: Array<Models.BillingPlan> = $derived.by(() => {
    const map = new Map(visiblePlans.map((p) => [p.group ?? p.$id, p]));

    return [...map.values()];
  });

  function pluralize(count: number, singular: string, plural?: string) {
    if (count === 1) return singular;
    return plural ?? `${singular}s`;
  }
</script>

<Card.Base>
  <Layout.Stack>
    <Tabs.Root stretch let:root>
      {#each uniquePlans as plan}
        <Tabs.Item.Button {root} active={selectedTab === plan.$id} on:click={() => (selectedTab = plan.$id)}>
          {plan.name}
        </Tabs.Item.Button>
      {/each}
    </Tabs.Root>

    <Typography.Text variant="m-600">{currentPlan.name} plan</Typography.Text>

    {@render appwritePlanView()}
  </Layout.Stack>
</Card.Base>

{#snippet appwritePlanView()}
  {#if planHasGroup(selectedTab, BillingPlanGroup.Starter)}
    {#if downgrade}
      <ul class="u-margin-block-start-8 list u-gap-4 u-small">
        <li class="list-item u-gap-4 u-cross-center">
          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"></span>
          <span class="text">
            Limited to {currentPlan.databases} {pluralize(currentPlan.databases, 'Database')}, {currentPlan.buckets}
            {pluralize(currentPlan.buckets, 'Bucket')}, {currentPlan.functions}
            {pluralize(currentPlan.functions, 'Function')} per project
          </span>
        </li>
        <li class="list-item u-gap-4 u-cross-center">
          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"></span>
          <span class="text">Limited to 1 organization member</span>
        </li>
        <li class="list-item u-gap-4 u-cross-center">
          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"></span>
          <span class="text">{currentPlan.bandwidth}GB bandwidth</span>
        </li>
        <li class="list-item u-gap-4 u-cross-center">
          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"></span>
          <span class="text">{currentPlan.storage}GB storage</span>
        </li>
        <li class="list-item u-gap-4 u-cross-center">
          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"></span>
          <span class="text">{formatNum(currentPlan.executions)} executions</span>
        </li>
        {#if currentPlan.domains > 0}
          <li class="list-item u-gap-4 u-cross-center">
            <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"></span>
            <span class="text">
              Limited to {currentPlan.domains} custom {pluralize(currentPlan.domains, 'domain')}
              per project
            </span>
          </li>
        {/if}
      </ul>
    {:else}
      <ul class="un-order-list">
        <li>
          Limited to {currentPlan.databases} {pluralize(currentPlan.databases, 'Database')}, {currentPlan.buckets}
          {pluralize(currentPlan.buckets, 'Bucket')}, {currentPlan.functions}
          {pluralize(currentPlan.functions, 'Function')} per project
        </li>
        <li>Limited to 1 organization member</li>
        <li>Limited to {currentPlan.bandwidth}GB bandwidth</li>
        <li>Limited to {currentPlan.storage}GB storage</li>
        <li>Limited to {formatNum(currentPlan.executions)} executions</li>
        {#if currentPlan.domains > 0}
          <li>Limited to {currentPlan.domains} custom {pluralize(currentPlan.domains, 'domain')} per project</li>
        {:else}
          <li>Unlimited custom domains</li>
        {/if}
      </ul>
    {/if}
  {:else if planHasGroup(selectedTab, BillingPlanGroup.Pro)}
    <Typography.Text>Everything in the Free plan, plus:</Typography.Text>
    <ul class="un-order-list">
      <li>Unlimited databases, buckets, functions, and custom domains</li>
      <li>Unlimited seats</li>
      <li>{currentPlan.bandwidth}GB bandwidth</li>
      <li>{currentPlan.storage}GB storage</li>
      <li>{formatNum(currentPlan.executions)} executions</li>
      <li>Email support</li>
    </ul>
  {:else if planHasGroup(selectedTab, BillingPlanGroup.Scale)}
    <Typography.Text>Everything in the Pro plan, plus:</Typography.Text>
    <ul class="un-order-list">
      <li>Unlimited seats</li>
      <li>Organization roles</li>
      <li>SOC-2, HIPAA compliance</li>
      <li>
        SSO
        <span class="inline-tag">Coming soon</span>
      </li>
      <li>Priority support</li>
    </ul>
  {/if}
{/snippet}

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { page } from '$app/state';
  import { formatNum } from '$lib/helpers/string';
  import { BillingPlanGroup, type Models } from '@appwrite.io/console';
  import { Card, Layout, Tabs, Typography } from '@appwrite.io/pink-svelte';
  import { getBasePlanFromGroup, planHasGroup, plansInfo } from '$lib/stores/billing';

  let {
    downgrade = false,
  }: {
    downgrade?: boolean;
  } = $props();

  let selectedTab: string = $state(getBasePlanFromGroup(BillingPlanGroup.Starter).$id);

  const currentPlan: Models.BillingPlan = $derived($plansInfo.get(selectedTab));
  const visiblePlans: Array<Models.BillingPlan> = $derived.by(() => {
    return page.data.plans.plans.filter((plan: Models.BillingPlan) => plan.group !== BillingPlanGroup.Scale);
  });

  const uniquePlans: Array<Models.BillingPlan> = $derived.by(() => {
    const map = new Map(visiblePlans.map((p) => [p.group ?? p.$id, p]));

    return [...map.values()];
  });

  function pluralize(count: number, singular: string, plural?: string) {
    if (count === 1) return singular;
    return plural ?? `${singular}s`;
  }
</script>

<Card.Base>
  <Layout.Stack>
    <Tabs.Root stretch let:root>
      {#each uniquePlans as plan}
        <Tabs.Item.Button {root} active={selectedTab === plan.$id} on:click={() => (selectedTab = plan.$id)}>
          {plan.name}
        </Tabs.Item.Button>
      {/each}
    </Tabs.Root>

    <Typography.Text variant="m-600">{currentPlan.name} plan</Typography.Text>

    {@render appwritePlanView()}
  </Layout.Stack>
</Card.Base>

{#snippet appwritePlanView()}
  {#if planHasGroup(selectedTab, BillingPlanGroup.Starter)}
    {#if downgrade}
      <ul class="u-margin-block-start-8 list u-gap-4 u-small">
        <li class="list-item u-gap-4 u-cross-center">
          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"></span>
          <span class="text">
            Limited to {currentPlan.databases}
            {pluralize(currentPlan.databases, 'Database')}, {currentPlan.buckets}
            {pluralize(currentPlan.buckets, 'Bucket')}, {currentPlan.functions}
            {pluralize(currentPlan.functions, 'Function')} per project
          </span>
        </li>
        <li class="list-item u-gap-4 u-cross-center">
          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"></span>
          <span class="text">Limited to 1 organization member</span>
        </li>
        <li class="list-item u-gap-4 u-cross-center">
          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"></span>
          <span class="text">
            {currentPlan.bandwidth}GB bandwidth
          </span>
        </li>
        <li class="list-item u-gap-4 u-cross-center">
          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"></span>
          <span class="text">
            {currentPlan.storage}GB storage
          </span>
        </li>
        <li class="list-item u-gap-4 u-cross-center">
          <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"></span>
          <span class="text">
            {formatNum(currentPlan.executions)} executions
          </span>
        </li>
        {#if currentPlan.domains > 0}
          <li class="list-item u-gap-4 u-cross-center">
            <span class="icon-arrow-down u-color-text-danger" aria-hidden="true"></span>
            <span class="text">
              Limited to {currentPlan.domains} custom {pluralize(currentPlan.domains, 'domain')}
              per project
            </span>
          </li>
        {/if}
      </ul>
    {:else}
      <ul class="un-order-list">
        <li>
          Limited to {currentPlan.databases}
          {pluralize(currentPlan.databases, 'Database')}, {currentPlan.buckets}
          {pluralize(currentPlan.buckets, 'Bucket')}, {currentPlan.functions}
          {pluralize(currentPlan.functions, 'Function')} per project
        </li>
        <li>Limited to 1 organization member</li>
        <li>
          Limited to {currentPlan.bandwidth}GB bandwidth
        </li>
        <li>
          Limited to {currentPlan.storage}GB storage
        </li>
        <li>
          Limited to {formatNum(currentPlan.executions)} executions
        </li>
        {#if currentPlan.domains > 0}
          <li>
            Limited to {currentPlan.domains} custom {pluralize(currentPlan.domains, 'domain')} per project
          </li>
        {:else}
          <li>Unlimited custom domains</li>
        {/if}
      </ul>
    {/if}
  {:else if planHasGroup(selectedTab, BillingPlanGroup.Pro)}
    <Typography.Text>Everything in the Free plan, plus:</Typography.Text>
    <ul class="un-order-list">
      <li>Unlimited databases, buckets, functions, and custom domains</li>
      <li>Unlimited seats</li>
      <li>{currentPlan.bandwidth}GB bandwidth</li>
      <li>{currentPlan.storage}GB storage</li>
      <li>{formatNum(currentPlan.executions)} executions</li>
      <li>Email support</li>
    </ul>
  {:else if planHasGroup(selectedTab, BillingPlanGroup.Scale)}
    <Typography.Text>Everything in the Pro plan, plus:</Typography.Text>
    <ul class="un-order-list">
      <li>Unlimited seats</li>
      <li>Organization roles</li>
      <li>SOC-2, HIPAA compliance</li>
      <li>
        SSO <span class="inline-tag">Coming soon</span>
      </li>
      <li>Priority support</li>
    </ul>
  {/if}
{/snippet}

`````
