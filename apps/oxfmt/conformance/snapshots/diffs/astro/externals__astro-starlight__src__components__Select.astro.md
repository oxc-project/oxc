# externals/astro-starlight/src/components/Select.astro

## Option 2

`````json
{"printWidth":120,"singleQuote":true,"semi":false,"astroAllowShorthand":true,"astroCompressHTML":"html","astro":{"allowShorthand":true,"compressHTML":"html"}}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -27,11 +27,9 @@
   <span class="icon label-icon">
     {Astro.props.icon ? <Icon name={Astro.props.icon} /> : <slot name="icon" />}
   </span>
   <select autocomplete="off">
-    {Astro.props.options.map(({ value, selected, label }) => (
-      <option {value} {selected} set:html={label} />
-    ))}
+    {Astro.props.options.map(({ value, selected, label }) => <option {value} {selected} set:html={label} />)}
   </select>
   <Icon name="down-caret" class="icon caret" />
 </label>
 

`````

### Actual (oxfmt)

`````astro
---
import Icon from '../user-components/Icon.astro'

interface Props {
  label: string
  icon?: Parameters<typeof Icon>[0]['name']
  width?: string
  options: Array<{
    label: string
    value: string
    selected: boolean
  }>
}

/**
 * The `autocomplete="off"` attribute is used to prevent the browser from automatically selecting a
 * value for this input, e.g. based on the user's previous selections, as this could lead to
 * incorrect values being selected for example when the user switches between languages and uses
 * the back button.
 * Note that this attribute is only useful when a value is not restored at a later stage, e.g. the
 * bfcache that ignores this attribute when restoring the value.
 */
---

<label style={`--sl-select-width: ${Astro.props.width}`}>
  <span class="sr-only">{Astro.props.label}</span>
  <span class="icon label-icon">
    {Astro.props.icon ? <Icon name={Astro.props.icon} /> : <slot name="icon" />}
  </span>
  <select autocomplete="off">
    {Astro.props.options.map(({ value, selected, label }) => <option {value} {selected} set:html={label} />)}
  </select>
  <Icon name="down-caret" class="icon caret" />
</label>

<style>
  @layer starlight.core {
    label {
      --sl-label-icon-size: 0.875rem;
      --sl-caret-size: 1.25rem;
      --sl-inline-padding: 0.5rem;
      position: relative;
      display: flex;
      align-items: center;
      gap: 0.25rem;
      color: var(--sl-color-gray-2);
    }

    label:hover {
      color: var(--sl-color-white);
    }

    .icon {
      display: flex;
      position: absolute;
      pointer-events: none;
    }

    select {
      border: 0;
      padding-block: 0.625rem;
      padding-inline: calc(var(--sl-label-icon-size) + var(--sl-inline-padding) + 0.25rem)
        calc(var(--sl-caret-size) + var(--sl-inline-padding) + 0.25rem);
      margin-inline: calc(var(--sl-inline-padding) * -1);
      width: calc(var(--sl-select-width) + var(--sl-inline-padding) * 2);
      background-color: transparent;
      text-overflow: ellipsis;
      color: inherit;
      cursor: pointer;
      appearance: none;
    }

    option {
      background-color: var(--sl-color-bg-nav);
      color: var(--sl-color-gray-1);
    }

    @media (min-width: 50rem) {
      select {
        font-size: var(--sl-text-sm);
      }
    }
  }

  @layer starlight.components {
    .label-icon {
      font-size: var(--sl-label-icon-size);
      inset-inline-start: 0;
    }

    .caret {
      font-size: var(--sl-caret-size);
      inset-inline-end: 0;
    }
  }
</style>

`````

### Expected (prettier)

`````astro
---
import Icon from '../user-components/Icon.astro'

interface Props {
  label: string
  icon?: Parameters<typeof Icon>[0]['name']
  width?: string
  options: Array<{
    label: string
    value: string
    selected: boolean
  }>
}

/**
 * The `autocomplete="off"` attribute is used to prevent the browser from automatically selecting a
 * value for this input, e.g. based on the user's previous selections, as this could lead to
 * incorrect values being selected for example when the user switches between languages and uses
 * the back button.
 * Note that this attribute is only useful when a value is not restored at a later stage, e.g. the
 * bfcache that ignores this attribute when restoring the value.
 */
---

<label style={`--sl-select-width: ${Astro.props.width}`}>
  <span class="sr-only">{Astro.props.label}</span>
  <span class="icon label-icon">
    {Astro.props.icon ? <Icon name={Astro.props.icon} /> : <slot name="icon" />}
  </span>
  <select autocomplete="off">
    {Astro.props.options.map(({ value, selected, label }) => (
      <option {value} {selected} set:html={label} />
    ))}
  </select>
  <Icon name="down-caret" class="icon caret" />
</label>

<style>
  @layer starlight.core {
    label {
      --sl-label-icon-size: 0.875rem;
      --sl-caret-size: 1.25rem;
      --sl-inline-padding: 0.5rem;
      position: relative;
      display: flex;
      align-items: center;
      gap: 0.25rem;
      color: var(--sl-color-gray-2);
    }

    label:hover {
      color: var(--sl-color-white);
    }

    .icon {
      display: flex;
      position: absolute;
      pointer-events: none;
    }

    select {
      border: 0;
      padding-block: 0.625rem;
      padding-inline: calc(var(--sl-label-icon-size) + var(--sl-inline-padding) + 0.25rem)
        calc(var(--sl-caret-size) + var(--sl-inline-padding) + 0.25rem);
      margin-inline: calc(var(--sl-inline-padding) * -1);
      width: calc(var(--sl-select-width) + var(--sl-inline-padding) * 2);
      background-color: transparent;
      text-overflow: ellipsis;
      color: inherit;
      cursor: pointer;
      appearance: none;
    }

    option {
      background-color: var(--sl-color-bg-nav);
      color: var(--sl-color-gray-1);
    }

    @media (min-width: 50rem) {
      select {
        font-size: var(--sl-text-sm);
      }
    }
  }

  @layer starlight.components {
    .label-icon {
      font-size: var(--sl-label-icon-size);
      inset-inline-start: 0;
    }

    .caret {
      font-size: var(--sl-caret-size);
      inset-inline-end: 0;
    }
  }
</style>

`````
