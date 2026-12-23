# externals/appwrite-console/variables/variableEditorModal.svelte

## Option 1

`````json
{"printWidth":80,"svelte":{}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -131,16 +131,11 @@
 
   <Layout.Stack gap="l">
     {#if secretVariables?.length > 0}
       <Alert.Inline status="info">
-        {secretVariables.length} secret variables are hidden from the editor. Their
-        values will remain unchanged. <Link
-          href={docsLink}
-          external
-          variant="muted"
-        >
-          Learn more
-        </Link>.
+        {secretVariables.length} secret variables are hidden from the editor.
+        Their values will remain unchanged.
+        <Link href={docsLink} external variant="muted">Learn more</Link>.
       </Alert.Inline>
     {/if}
     <Layout.Stack gap="s">
       <Tabs.Root stretch let:root>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { Submit, trackError, trackEvent } from "$lib/actions/analytics";
  import Copy from "$lib/components/copy.svelte";
  import Modal from "$lib/components/modal.svelte";
  import Button from "$lib/elements/forms/button.svelte";
  import { addNotification } from "$lib/stores/notifications";
  import { parse } from "$lib/helpers/envfile";
  import { validateVariables } from "$lib/helpers/variables";
  import { Alert, Icon, Layout, Tabs } from "@appwrite.io/pink-svelte";
  import { IconDownload, IconDuplicate } from "@appwrite.io/pink-icons-svelte";
  import { InputTextarea } from "$lib/elements/forms";
  import type { Models } from "@appwrite.io/console";
  import { Link } from "$lib/elements";

  export let showEditor = false;
  export let variables: Partial<Models.Variable>[];
  export let docsLink =
    "https://appwrite.io/docs/products/sites/develop#accessing-environment-variables";

  const editableVariables = variables.filter((variable) => !variable.secret);
  const secretVariables = variables.filter((variable) => variable.secret);

  let error = "";
  let envCode = editableVariables
    .map((variable) => `${variable.key}=${variable.value}`)
    .join("\n");
  let jsonCode = JSON.stringify(
    JSON.parse(
      `{${editableVariables
        .map(
          (variable) =>
            `"${variable.key}":"${variable.value.split('"').join('\\"')}"`,
        )
        .join(",")}}`,
    ),
    null,
    2,
  );
  let baseEnvCode = envCode;
  let baseJsonCode = jsonCode;

  if (jsonCode === "{}") {
    jsonCode = "";
    baseJsonCode = "";
  }

  let tab: "env" | "json" = "env";

  async function handleSubmit() {
    try {
      const vars =
        tab === "env" ? parse(envCode) : JSON.parse(jsonCode ? jsonCode : "{}");
      const entries = Object.entries(vars);

      const validationError = validateVariables(
        entries.map(([key, value]) => ({ key, value })),
      );
      if (validationError) {
        throw new Error(validationError);
      }

      // Update or remove editable variables
      editableVariables.map((variable) => {
        const newValue = vars[variable.key] ?? null;

        if (newValue === null) {
          variables = variables.filter((v) => v.key !== variable.key);
        } else if (newValue !== variable.value) {
          variable.value = newValue;
        }
        delete vars[variable.key];
      });

      // Add new variables, skipping keys that exist in secret variables
      Object.keys(vars).map(async (key) => {
        if (!secretVariables.some((v) => v.key === key)) {
          const value = vars[key];
          variables.push({ key, value });
        }
      });

      // Ensure secret variables are preserved
      variables = [...secretVariables, ...variables.filter((v) => !v.secret)];

      showEditor = false;

      addNotification({
        type: "success",
        message: `Variables have been updated.`,
      });

      trackEvent(Submit.VariableEditor);
    } catch (e) {
      error = e.message;
      trackError(e, Submit.VariableEditor);
    }
  }

  function downloadVariables() {
    const content = tab === "json" ? jsonCode : envCode;
    const fileName = tab === "json" ? "vars.json" : ".env";
    const type = tab === "json" ? "application/json" : "application/x-envoy";

    const file = new File([content], fileName, {
      type,
    });

    const link = document.createElement("a");
    const url = URL.createObjectURL(file);

    link.href = url;
    link.download = file.name;
    document.body.appendChild(link);
    link.click();

    document.body.removeChild(link);
    window.URL.revokeObjectURL(url);
  }

  $: isButtonDisabled =
    (tab === "env" && baseEnvCode === envCode) ||
    (tab === "json" && baseJsonCode === jsonCode);

  // TODO: merge this component with the rawVariableEditor?
</script>

<Modal title="Editor" bind:show={showEditor} onSubmit={handleSubmit} bind:error>
  <p slot="description">
    Add, edit, or delete environment variables using a raw editor.
  </p>

  <Layout.Stack gap="l">
    {#if secretVariables?.length > 0}
      <Alert.Inline status="info">
        {secretVariables.length} secret variables are hidden from the editor.
        Their values will remain unchanged.
        <Link href={docsLink} external variant="muted">Learn more</Link>.
      </Alert.Inline>
    {/if}
    <Layout.Stack gap="s">
      <Tabs.Root stretch let:root>
        <Tabs.Item.Button
          {root}
          on:click={() => (tab = "env")}
          active={tab === "env"}
        >
          ENV
        </Tabs.Item.Button>
        <Tabs.Item.Button
          {root}
          on:click={() => (tab = "json")}
          active={tab === "json"}
        >
          JSON
        </Tabs.Item.Button>
      </Tabs.Root>

      <Layout.Stack gap="xxs">
        {#if tab === "env"}
          <InputTextarea
            id="variables"
            bind:value={envCode}
            rows={10}
            placeholder={`SECRET_KEY=dQw4w9WgXcQ...`}
          />
        {:else if tab === "json"}
          <InputTextarea
            id="variables"
            bind:value={jsonCode}
            rows={10}
            placeholder={`{\n  "SECRET_KEY": "dQw4w9WgXcQ..."\n}`}
          />
        {/if}
        <Layout.Stack direction="row">
          <Button size="xs" on:click={() => downloadVariables()} compact>
            <Icon slot="start" icon={IconDownload} />
            Download
          </Button>

          <Copy value={tab == "json" ? jsonCode : envCode}>
            <Button size="xs" compact>
              <Icon slot="start" icon={IconDuplicate} />
              Copy
            </Button>
          </Copy>
        </Layout.Stack>
      </Layout.Stack>
    </Layout.Stack>
  </Layout.Stack>

  <svelte:fragment slot="footer">
    <Button secondary on:click={() => (showEditor = false)}>Cancel</Button>
    <Button submit disabled={isButtonDisabled}>Save</Button>
  </svelte:fragment>
</Modal>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { Submit, trackError, trackEvent } from "$lib/actions/analytics";
  import Copy from "$lib/components/copy.svelte";
  import Modal from "$lib/components/modal.svelte";
  import Button from "$lib/elements/forms/button.svelte";
  import { addNotification } from "$lib/stores/notifications";
  import { parse } from "$lib/helpers/envfile";
  import { validateVariables } from "$lib/helpers/variables";
  import { Alert, Icon, Layout, Tabs } from "@appwrite.io/pink-svelte";
  import { IconDownload, IconDuplicate } from "@appwrite.io/pink-icons-svelte";
  import { InputTextarea } from "$lib/elements/forms";
  import type { Models } from "@appwrite.io/console";
  import { Link } from "$lib/elements";

  export let showEditor = false;
  export let variables: Partial<Models.Variable>[];
  export let docsLink =
    "https://appwrite.io/docs/products/sites/develop#accessing-environment-variables";

  const editableVariables = variables.filter((variable) => !variable.secret);
  const secretVariables = variables.filter((variable) => variable.secret);

  let error = "";
  let envCode = editableVariables
    .map((variable) => `${variable.key}=${variable.value}`)
    .join("\n");
  let jsonCode = JSON.stringify(
    JSON.parse(
      `{${editableVariables
        .map(
          (variable) =>
            `"${variable.key}":"${variable.value.split('"').join('\\"')}"`,
        )
        .join(",")}}`,
    ),
    null,
    2,
  );
  let baseEnvCode = envCode;
  let baseJsonCode = jsonCode;

  if (jsonCode === "{}") {
    jsonCode = "";
    baseJsonCode = "";
  }

  let tab: "env" | "json" = "env";

  async function handleSubmit() {
    try {
      const vars =
        tab === "env" ? parse(envCode) : JSON.parse(jsonCode ? jsonCode : "{}");
      const entries = Object.entries(vars);

      const validationError = validateVariables(
        entries.map(([key, value]) => ({ key, value })),
      );
      if (validationError) {
        throw new Error(validationError);
      }

      // Update or remove editable variables
      editableVariables.map((variable) => {
        const newValue = vars[variable.key] ?? null;

        if (newValue === null) {
          variables = variables.filter((v) => v.key !== variable.key);
        } else if (newValue !== variable.value) {
          variable.value = newValue;
        }
        delete vars[variable.key];
      });

      // Add new variables, skipping keys that exist in secret variables
      Object.keys(vars).map(async (key) => {
        if (!secretVariables.some((v) => v.key === key)) {
          const value = vars[key];
          variables.push({ key, value });
        }
      });

      // Ensure secret variables are preserved
      variables = [...secretVariables, ...variables.filter((v) => !v.secret)];

      showEditor = false;

      addNotification({
        type: "success",
        message: `Variables have been updated.`,
      });

      trackEvent(Submit.VariableEditor);
    } catch (e) {
      error = e.message;
      trackError(e, Submit.VariableEditor);
    }
  }

  function downloadVariables() {
    const content = tab === "json" ? jsonCode : envCode;
    const fileName = tab === "json" ? "vars.json" : ".env";
    const type = tab === "json" ? "application/json" : "application/x-envoy";

    const file = new File([content], fileName, {
      type,
    });

    const link = document.createElement("a");
    const url = URL.createObjectURL(file);

    link.href = url;
    link.download = file.name;
    document.body.appendChild(link);
    link.click();

    document.body.removeChild(link);
    window.URL.revokeObjectURL(url);
  }

  $: isButtonDisabled =
    (tab === "env" && baseEnvCode === envCode) ||
    (tab === "json" && baseJsonCode === jsonCode);

  // TODO: merge this component with the rawVariableEditor?
</script>

<Modal title="Editor" bind:show={showEditor} onSubmit={handleSubmit} bind:error>
  <p slot="description">
    Add, edit, or delete environment variables using a raw editor.
  </p>

  <Layout.Stack gap="l">
    {#if secretVariables?.length > 0}
      <Alert.Inline status="info">
        {secretVariables.length} secret variables are hidden from the editor. Their
        values will remain unchanged. <Link
          href={docsLink}
          external
          variant="muted"
        >
          Learn more
        </Link>.
      </Alert.Inline>
    {/if}
    <Layout.Stack gap="s">
      <Tabs.Root stretch let:root>
        <Tabs.Item.Button
          {root}
          on:click={() => (tab = "env")}
          active={tab === "env"}
        >
          ENV
        </Tabs.Item.Button>
        <Tabs.Item.Button
          {root}
          on:click={() => (tab = "json")}
          active={tab === "json"}
        >
          JSON
        </Tabs.Item.Button>
      </Tabs.Root>

      <Layout.Stack gap="xxs">
        {#if tab === "env"}
          <InputTextarea
            id="variables"
            bind:value={envCode}
            rows={10}
            placeholder={`SECRET_KEY=dQw4w9WgXcQ...`}
          />
        {:else if tab === "json"}
          <InputTextarea
            id="variables"
            bind:value={jsonCode}
            rows={10}
            placeholder={`{\n  "SECRET_KEY": "dQw4w9WgXcQ..."\n}`}
          />
        {/if}
        <Layout.Stack direction="row">
          <Button size="xs" on:click={() => downloadVariables()} compact>
            <Icon slot="start" icon={IconDownload} />
            Download
          </Button>

          <Copy value={tab == "json" ? jsonCode : envCode}>
            <Button size="xs" compact>
              <Icon slot="start" icon={IconDuplicate} />
              Copy
            </Button>
          </Copy>
        </Layout.Stack>
      </Layout.Stack>
    </Layout.Stack>
  </Layout.Stack>

  <svelte:fragment slot="footer">
    <Button secondary on:click={() => (showEditor = false)}>Cancel</Button>
    <Button submit disabled={isButtonDisabled}>Save</Button>
  </svelte:fragment>
</Modal>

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
@@ -118,14 +118,11 @@
 
   <Layout.Stack gap="l">
     {#if secretVariables?.length > 0}
       <Alert.Inline status="info">
-        {secretVariables.length} secret variables are hidden from the editor. Their values will remain unchanged. <Link
-          href={docsLink}
-          external
-          variant="muted">
-          Learn more
-        </Link>.
+        {secretVariables.length} secret variables are hidden from the editor. Their values will remain unchanged.
+        <Link href={docsLink} external variant="muted">Learn more</Link>
+        .
       </Alert.Inline>
     {/if}
     <Layout.Stack gap="s">
       <Tabs.Root stretch let:root>

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { Submit, trackError, trackEvent } from '$lib/actions/analytics';
  import Copy from '$lib/components/copy.svelte';
  import Modal from '$lib/components/modal.svelte';
  import Button from '$lib/elements/forms/button.svelte';
  import { addNotification } from '$lib/stores/notifications';
  import { parse } from '$lib/helpers/envfile';
  import { validateVariables } from '$lib/helpers/variables';
  import { Alert, Icon, Layout, Tabs } from '@appwrite.io/pink-svelte';
  import { IconDownload, IconDuplicate } from '@appwrite.io/pink-icons-svelte';
  import { InputTextarea } from '$lib/elements/forms';
  import type { Models } from '@appwrite.io/console';
  import { Link } from '$lib/elements';

  export let showEditor = false;
  export let variables: Partial<Models.Variable>[];
  export let docsLink = 'https://appwrite.io/docs/products/sites/develop#accessing-environment-variables';

  const editableVariables = variables.filter((variable) => !variable.secret);
  const secretVariables = variables.filter((variable) => variable.secret);

  let error = '';
  let envCode = editableVariables.map((variable) => `${variable.key}=${variable.value}`).join('\n');
  let jsonCode = JSON.stringify(
    JSON.parse(
      `{${editableVariables
        .map((variable) => `"${variable.key}":"${variable.value.split('"').join('\\"')}"`)
        .join(',')}}`,
    ),
    null,
    2,
  );
  let baseEnvCode = envCode;
  let baseJsonCode = jsonCode;

  if (jsonCode === '{}') {
    jsonCode = '';
    baseJsonCode = '';
  }

  let tab: 'env' | 'json' = 'env';

  async function handleSubmit() {
    try {
      const vars = tab === 'env' ? parse(envCode) : JSON.parse(jsonCode ? jsonCode : '{}');
      const entries = Object.entries(vars);

      const validationError = validateVariables(entries.map(([key, value]) => ({ key, value })));
      if (validationError) {
        throw new Error(validationError);
      }

      // Update or remove editable variables
      editableVariables.map((variable) => {
        const newValue = vars[variable.key] ?? null;

        if (newValue === null) {
          variables = variables.filter((v) => v.key !== variable.key);
        } else if (newValue !== variable.value) {
          variable.value = newValue;
        }
        delete vars[variable.key];
      });

      // Add new variables, skipping keys that exist in secret variables
      Object.keys(vars).map(async (key) => {
        if (!secretVariables.some((v) => v.key === key)) {
          const value = vars[key];
          variables.push({ key, value });
        }
      });

      // Ensure secret variables are preserved
      variables = [...secretVariables, ...variables.filter((v) => !v.secret)];

      showEditor = false;

      addNotification({
        type: 'success',
        message: `Variables have been updated.`,
      });

      trackEvent(Submit.VariableEditor);
    } catch (e) {
      error = e.message;
      trackError(e, Submit.VariableEditor);
    }
  }

  function downloadVariables() {
    const content = tab === 'json' ? jsonCode : envCode;
    const fileName = tab === 'json' ? 'vars.json' : '.env';
    const type = tab === 'json' ? 'application/json' : 'application/x-envoy';

    const file = new File([content], fileName, {
      type,
    });

    const link = document.createElement('a');
    const url = URL.createObjectURL(file);

    link.href = url;
    link.download = file.name;
    document.body.appendChild(link);
    link.click();

    document.body.removeChild(link);
    window.URL.revokeObjectURL(url);
  }

  $: isButtonDisabled = (tab === 'env' && baseEnvCode === envCode) || (tab === 'json' && baseJsonCode === jsonCode);

  // TODO: merge this component with the rawVariableEditor?
</script>

<Modal title="Editor" bind:show={showEditor} onSubmit={handleSubmit} bind:error>
  <p slot="description">Add, edit, or delete environment variables using a raw editor.</p>

  <Layout.Stack gap="l">
    {#if secretVariables?.length > 0}
      <Alert.Inline status="info">
        {secretVariables.length} secret variables are hidden from the editor. Their values will remain unchanged.
        <Link href={docsLink} external variant="muted">Learn more</Link>
        .
      </Alert.Inline>
    {/if}
    <Layout.Stack gap="s">
      <Tabs.Root stretch let:root>
        <Tabs.Item.Button {root} on:click={() => (tab = 'env')} active={tab === 'env'}>ENV</Tabs.Item.Button>
        <Tabs.Item.Button {root} on:click={() => (tab = 'json')} active={tab === 'json'}>JSON</Tabs.Item.Button>
      </Tabs.Root>

      <Layout.Stack gap="xxs">
        {#if tab === 'env'}
          <InputTextarea id="variables" bind:value={envCode} rows={10} placeholder={`SECRET_KEY=dQw4w9WgXcQ...`} />
        {:else if tab === 'json'}
          <InputTextarea
            id="variables"
            bind:value={jsonCode}
            rows={10}
            placeholder={`{\n  "SECRET_KEY": "dQw4w9WgXcQ..."\n}`} />
        {/if}
        <Layout.Stack direction="row">
          <Button size="xs" on:click={() => downloadVariables()} compact>
            <Icon slot="start" icon={IconDownload} />
            Download
          </Button>

          <Copy value={tab == 'json' ? jsonCode : envCode}>
            <Button size="xs" compact>
              <Icon slot="start" icon={IconDuplicate} />
              Copy
            </Button>
          </Copy>
        </Layout.Stack>
      </Layout.Stack>
    </Layout.Stack>
  </Layout.Stack>

  <svelte:fragment slot="footer">
    <Button secondary on:click={() => (showEditor = false)}>Cancel</Button>
    <Button submit disabled={isButtonDisabled}>Save</Button>
  </svelte:fragment>
</Modal>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { Submit, trackError, trackEvent } from '$lib/actions/analytics';
  import Copy from '$lib/components/copy.svelte';
  import Modal from '$lib/components/modal.svelte';
  import Button from '$lib/elements/forms/button.svelte';
  import { addNotification } from '$lib/stores/notifications';
  import { parse } from '$lib/helpers/envfile';
  import { validateVariables } from '$lib/helpers/variables';
  import { Alert, Icon, Layout, Tabs } from '@appwrite.io/pink-svelte';
  import { IconDownload, IconDuplicate } from '@appwrite.io/pink-icons-svelte';
  import { InputTextarea } from '$lib/elements/forms';
  import type { Models } from '@appwrite.io/console';
  import { Link } from '$lib/elements';

  export let showEditor = false;
  export let variables: Partial<Models.Variable>[];
  export let docsLink = 'https://appwrite.io/docs/products/sites/develop#accessing-environment-variables';

  const editableVariables = variables.filter((variable) => !variable.secret);
  const secretVariables = variables.filter((variable) => variable.secret);

  let error = '';
  let envCode = editableVariables.map((variable) => `${variable.key}=${variable.value}`).join('\n');
  let jsonCode = JSON.stringify(
    JSON.parse(
      `{${editableVariables
        .map((variable) => `"${variable.key}":"${variable.value.split('"').join('\\"')}"`)
        .join(',')}}`,
    ),
    null,
    2,
  );
  let baseEnvCode = envCode;
  let baseJsonCode = jsonCode;

  if (jsonCode === '{}') {
    jsonCode = '';
    baseJsonCode = '';
  }

  let tab: 'env' | 'json' = 'env';

  async function handleSubmit() {
    try {
      const vars = tab === 'env' ? parse(envCode) : JSON.parse(jsonCode ? jsonCode : '{}');
      const entries = Object.entries(vars);

      const validationError = validateVariables(entries.map(([key, value]) => ({ key, value })));
      if (validationError) {
        throw new Error(validationError);
      }

      // Update or remove editable variables
      editableVariables.map((variable) => {
        const newValue = vars[variable.key] ?? null;

        if (newValue === null) {
          variables = variables.filter((v) => v.key !== variable.key);
        } else if (newValue !== variable.value) {
          variable.value = newValue;
        }
        delete vars[variable.key];
      });

      // Add new variables, skipping keys that exist in secret variables
      Object.keys(vars).map(async (key) => {
        if (!secretVariables.some((v) => v.key === key)) {
          const value = vars[key];
          variables.push({ key, value });
        }
      });

      // Ensure secret variables are preserved
      variables = [...secretVariables, ...variables.filter((v) => !v.secret)];

      showEditor = false;

      addNotification({
        type: 'success',
        message: `Variables have been updated.`,
      });

      trackEvent(Submit.VariableEditor);
    } catch (e) {
      error = e.message;
      trackError(e, Submit.VariableEditor);
    }
  }

  function downloadVariables() {
    const content = tab === 'json' ? jsonCode : envCode;
    const fileName = tab === 'json' ? 'vars.json' : '.env';
    const type = tab === 'json' ? 'application/json' : 'application/x-envoy';

    const file = new File([content], fileName, {
      type,
    });

    const link = document.createElement('a');
    const url = URL.createObjectURL(file);

    link.href = url;
    link.download = file.name;
    document.body.appendChild(link);
    link.click();

    document.body.removeChild(link);
    window.URL.revokeObjectURL(url);
  }

  $: isButtonDisabled = (tab === 'env' && baseEnvCode === envCode) || (tab === 'json' && baseJsonCode === jsonCode);

  // TODO: merge this component with the rawVariableEditor?
</script>

<Modal title="Editor" bind:show={showEditor} onSubmit={handleSubmit} bind:error>
  <p slot="description">Add, edit, or delete environment variables using a raw editor.</p>

  <Layout.Stack gap="l">
    {#if secretVariables?.length > 0}
      <Alert.Inline status="info">
        {secretVariables.length} secret variables are hidden from the editor. Their values will remain unchanged. <Link
          href={docsLink}
          external
          variant="muted">
          Learn more
        </Link>.
      </Alert.Inline>
    {/if}
    <Layout.Stack gap="s">
      <Tabs.Root stretch let:root>
        <Tabs.Item.Button {root} on:click={() => (tab = 'env')} active={tab === 'env'}>ENV</Tabs.Item.Button>
        <Tabs.Item.Button {root} on:click={() => (tab = 'json')} active={tab === 'json'}>JSON</Tabs.Item.Button>
      </Tabs.Root>

      <Layout.Stack gap="xxs">
        {#if tab === 'env'}
          <InputTextarea id="variables" bind:value={envCode} rows={10} placeholder={`SECRET_KEY=dQw4w9WgXcQ...`} />
        {:else if tab === 'json'}
          <InputTextarea
            id="variables"
            bind:value={jsonCode}
            rows={10}
            placeholder={`{\n  "SECRET_KEY": "dQw4w9WgXcQ..."\n}`} />
        {/if}
        <Layout.Stack direction="row">
          <Button size="xs" on:click={() => downloadVariables()} compact>
            <Icon slot="start" icon={IconDownload} />
            Download
          </Button>

          <Copy value={tab == 'json' ? jsonCode : envCode}>
            <Button size="xs" compact>
              <Icon slot="start" icon={IconDuplicate} />
              Copy
            </Button>
          </Copy>
        </Layout.Stack>
      </Layout.Stack>
    </Layout.Stack>
  </Layout.Stack>

  <svelte:fragment slot="footer">
    <Button secondary on:click={() => (showEditor = false)}>Cancel</Button>
    <Button submit disabled={isButtonDisabled}>Save</Button>
  </svelte:fragment>
</Modal>

`````
