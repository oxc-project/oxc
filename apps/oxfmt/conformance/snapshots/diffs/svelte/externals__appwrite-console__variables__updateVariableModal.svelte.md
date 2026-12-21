# externals/appwrite-console/variables/updateVariableModal.svelte

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"htmlWhitespaceSensitivity":"ignore","bracketSameLine":true,"svelteIndentScriptAndStyle":true,"svelteSortOrder":"options-scripts-styles-markup","svelte":{"indentScriptAndStyle":true,"sortOrder":"options-scripts-styles-markup"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -50,9 +50,10 @@
   <span slot="description">
     Update the environment variable for your {productLabel}. Global variables can be set in
     <Link variant="muted" href={`${base}/project-${page.params.region}-${page.params.project}/settings`}>
       project settings
-    </Link>.
+    </Link>
+    .
   </span>
   <Layout.Stack gap="xxl">
     <Layout.Stack direction="row">
       <InputText

`````

### Actual (oxfmt)

`````svelte
<script lang="ts">
  import { Button } from '$lib/elements/forms';
  import { Modal } from '$lib/components';
  import { InputText } from '$lib/elements/forms';
  import type { Models } from '@appwrite.io/console';
  import { base } from '$app/paths';
  import { Layout, Selector } from '@appwrite.io/pink-svelte';
  import { Link } from '$lib/elements';
  import { page } from '$app/state';
  import { validateVariables } from '$lib/helpers/variables';

  export let show = false;
  export let selectedVar: Partial<Models.Variable>;
  export let variables: Partial<Models.Variable>[];
  export let productLabel = 'site';

  let pair = {
    $id: selectedVar?.$id,
    key: selectedVar?.key,
    value: selectedVar?.value,
    secret: selectedVar?.secret,
  };

  let error = '';

  function handleVariable() {
    const validationError = validateVariables([pair]);
    if (validationError) {
      error = validationError;
      return;
    }

    if (selectedVar) {
      variables = variables.map((variable) => {
        const match = selectedVar.$id ? variable.$id === selectedVar.$id : variable.key === selectedVar.key;
        return match ? pair : variable;
      });
    } else {
      variables = [...variables, pair];
    }
    show = false;
  }

  $: if (!show) {
    selectedVar = null;
  }
</script>

<Modal bind:show onSubmit={handleVariable} title="Update variable" bind:error>
  <span slot="description">
    Update the environment variable for your {productLabel}. Global variables can be set in
    <Link variant="muted" href={`${base}/project-${page.params.region}-${page.params.project}/settings`}>
      project settings
    </Link>
    .
  </span>
  <Layout.Stack gap="xxl">
    <Layout.Stack direction="row">
      <InputText
        id="key"
        label="Key"
        placeholder="ENTER_KEY"
        bind:value={pair.key}
        required
        autofocus
        autocomplete={false} />
      <InputText id="value" label="Value" placeholder="Enter value" bind:value={pair.value} />
    </Layout.Stack>
    <Selector.Checkbox
      size="s"
      id="secret"
      label="Secret"
      bind:checked={pair.secret}
      description="If selected, you and your team won't be able to read the values after creation." />
  </Layout.Stack>
  <svelte:fragment slot="footer">
    <Button secondary on:click={() => (show = false)}>Cancel</Button>
    <Button submit>{selectedVar ? 'Update' : 'Create'}</Button>
  </svelte:fragment>
</Modal>

`````

### Expected (prettier)

`````svelte
<script lang="ts">
  import { Button } from '$lib/elements/forms';
  import { Modal } from '$lib/components';
  import { InputText } from '$lib/elements/forms';
  import type { Models } from '@appwrite.io/console';
  import { base } from '$app/paths';
  import { Layout, Selector } from '@appwrite.io/pink-svelte';
  import { Link } from '$lib/elements';
  import { page } from '$app/state';
  import { validateVariables } from '$lib/helpers/variables';

  export let show = false;
  export let selectedVar: Partial<Models.Variable>;
  export let variables: Partial<Models.Variable>[];
  export let productLabel = 'site';

  let pair = {
    $id: selectedVar?.$id,
    key: selectedVar?.key,
    value: selectedVar?.value,
    secret: selectedVar?.secret,
  };

  let error = '';

  function handleVariable() {
    const validationError = validateVariables([pair]);
    if (validationError) {
      error = validationError;
      return;
    }

    if (selectedVar) {
      variables = variables.map((variable) => {
        const match = selectedVar.$id ? variable.$id === selectedVar.$id : variable.key === selectedVar.key;
        return match ? pair : variable;
      });
    } else {
      variables = [...variables, pair];
    }
    show = false;
  }

  $: if (!show) {
    selectedVar = null;
  }
</script>

<Modal bind:show onSubmit={handleVariable} title="Update variable" bind:error>
  <span slot="description">
    Update the environment variable for your {productLabel}. Global variables can be set in
    <Link variant="muted" href={`${base}/project-${page.params.region}-${page.params.project}/settings`}>
      project settings
    </Link>.
  </span>
  <Layout.Stack gap="xxl">
    <Layout.Stack direction="row">
      <InputText
        id="key"
        label="Key"
        placeholder="ENTER_KEY"
        bind:value={pair.key}
        required
        autofocus
        autocomplete={false} />
      <InputText id="value" label="Value" placeholder="Enter value" bind:value={pair.value} />
    </Layout.Stack>
    <Selector.Checkbox
      size="s"
      id="secret"
      label="Secret"
      bind:checked={pair.secret}
      description="If selected, you and your team won't be able to read the values after creation." />
  </Layout.Stack>
  <svelte:fragment slot="footer">
    <Button secondary on:click={() => (show = false)}>Cancel</Button>
    <Button submit>{selectedVar ? 'Update' : 'Create'}</Button>
  </svelte:fragment>
</Modal>

`````
