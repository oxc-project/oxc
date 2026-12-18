# externals/bitwarden-components/src/table/v2/bit-table-toolbar.component.html

## Option 1

`````json
{"printWidth":80}
`````

### Diff

`````diff
===================================================================
--- prettier
+++ oxfmt
@@ -99,10 +99,9 @@
           <!-- No whitespace between the parts: it would render as spaces. -->
           {{ parts.before
           }}<span class="tw-font-semibold tw-text-fg-heading">{{
             parts.range
-          }}</span
-          >{{ parts.after }}
+          }}</span>{{ parts.after }}
         } @else {
           {{ "itemCount" | i18n: itemCount() }}
         }
       </span>

`````

### Actual (oxfmt)

`````html
<!--
  Two rows: the search and any `slot=end` dev controls share the top row; the
  filter chips get their own row beneath. The filter row is the unit that collapses
  into a single trigger + dialog.
  `tw-min-w-0` keeps it from growing past a `bitCollapseOnScroll` grid to fit the chip group.
-->
<div class="tw-relative tw-flex tw-flex-col tw-min-w-0">
  <div #searchRow [class]="searchRowClasses()">
    <div [class]="searchClasses()">
      <ng-content select="bit-search"></ng-content>
    </div>
    <!-- Collapsed, the chip row is replaced by this single trigger + applied-count berry. -->
    @if (showFilterTrigger()) {
      <div class="tw-relative tw-flex-none">
        <button
          type="button"
          bitIconButton="bwi-sliders"
          #filterButton
          [label]="'filters' | i18n"
          (click)="openFilterDialog()"
        ></button>
        @if (appliedCount()) {
          <bit-berry
            class="tw-pointer-events-none tw-absolute tw-end-0 tw-top-0"
            [value]="appliedCount()"
          ></bit-berry>
        }
      </div>
    }
    <bit-button-group
      class="empty:tw-hidden"
      [class]="endSlotClasses()"
      [orientation]="endSlotOrientation()"
      [fullWidth]="!endInline()"
    >
      @if (canCustomizeColumns()) {
        <button
          type="button"
          data-testid="customize-columns"
          bitButton
          buttonType="secondary"
          startIcon="bwi-grid"
          (click)="openCustomizeColumns()"
        >
          {{ "customize" | i18n }}
        </button>
      }
      <ng-content select="[slot=end]"></ng-content>
    </bit-button-group>
  </div>
  <!--
    The filter row: the projected chips and the item count. Hidden (not removed) while
    collapsed so the chips stay instantiated to back the dialog and the active-filter chips below.
  -->
  <div
    #filterRow
    bitOverflowList
    [gap]="8"
    [items]="overflowItems()"
    [class]="filterRowClasses()"
  >
    <!--
      Its own box so a popover can anchor to the chips alone. The `@if` keeps a search-only
      toolbar's row childless (absent a range label), so `empty:tw-hidden` collapses it.
    -->
    @if (hasFilters()) {
      <div #filterChips class="tw-flex tw-items-center tw-gap-2">
        <ng-content
          select="bit-filter-menu, bit-filter-toggle, bit-filter-divider"
        ></ng-content>
        <!--
          Hidden by class, not `@if`: a changed item set drops the overflow list's cached widths
          and flashes the row expanded. `tw-hidden` survives its measurement reveal.
        -->
        <button
          bitOverflowItem
          [class.tw-hidden]="!appliedCount()"
          id="bit-table-toolbar_button_clear-all"
          bitButton
          buttonType="subtleGhost"
          size="small"
          type="button"
          startIcon="bwi-clear"
          (click)="clearAll()"
        >
          {{ "clearAll" | i18n }}
        </button>
      </div>
    }
    @if (showCount()) {
      <!-- Not an overflow item: its width is reserved, so the row collapses before it is crowded out. -->
      <span
        bitOverflowTrigger
        alwaysShow
        data-testid="table-toolbar-count"
        class="tw-ms-auto tw-whitespace-nowrap tw-text-sm tw-tabular-nums tw-text-fg-body-subtle"
      >
        @if (rangeParts(); as parts) {
          <!-- No whitespace between the parts: it would render as spaces. -->
          {{ parts.before
          }}<span class="tw-font-semibold tw-text-fg-heading">{{
            parts.range
          }}</span>{{ parts.after }}
        } @else {
          {{ "itemCount" | i18n: itemCount() }}
        }
      </span>
    }
  </div>
  <!-- Collapsed, a single row of just the active filters, overflowing behind a "+N" chip. -->
  @if (collapsed() && activeFilters().length) {
    <div #activeChipRow [class]="activeFilterRowClasses()">
      <bit-chip-group
        class="tw-block"
        dismissible
        [chips]="activeChipItems()"
        (chipDismiss)="clearChip($event)"
      ></bit-chip-group>
    </div>
  }
</div>

`````

### Expected (prettier)

`````html
<!--
  Two rows: the search and any `slot=end` dev controls share the top row; the
  filter chips get their own row beneath. The filter row is the unit that collapses
  into a single trigger + dialog.
  `tw-min-w-0` keeps it from growing past a `bitCollapseOnScroll` grid to fit the chip group.
-->
<div class="tw-relative tw-flex tw-flex-col tw-min-w-0">
  <div #searchRow [class]="searchRowClasses()">
    <div [class]="searchClasses()">
      <ng-content select="bit-search"></ng-content>
    </div>
    <!-- Collapsed, the chip row is replaced by this single trigger + applied-count berry. -->
    @if (showFilterTrigger()) {
      <div class="tw-relative tw-flex-none">
        <button
          type="button"
          bitIconButton="bwi-sliders"
          #filterButton
          [label]="'filters' | i18n"
          (click)="openFilterDialog()"
        ></button>
        @if (appliedCount()) {
          <bit-berry
            class="tw-pointer-events-none tw-absolute tw-end-0 tw-top-0"
            [value]="appliedCount()"
          ></bit-berry>
        }
      </div>
    }
    <bit-button-group
      class="empty:tw-hidden"
      [class]="endSlotClasses()"
      [orientation]="endSlotOrientation()"
      [fullWidth]="!endInline()"
    >
      @if (canCustomizeColumns()) {
        <button
          type="button"
          data-testid="customize-columns"
          bitButton
          buttonType="secondary"
          startIcon="bwi-grid"
          (click)="openCustomizeColumns()"
        >
          {{ "customize" | i18n }}
        </button>
      }
      <ng-content select="[slot=end]"></ng-content>
    </bit-button-group>
  </div>
  <!--
    The filter row: the projected chips and the item count. Hidden (not removed) while
    collapsed so the chips stay instantiated to back the dialog and the active-filter chips below.
  -->
  <div
    #filterRow
    bitOverflowList
    [gap]="8"
    [items]="overflowItems()"
    [class]="filterRowClasses()"
  >
    <!--
      Its own box so a popover can anchor to the chips alone. The `@if` keeps a search-only
      toolbar's row childless (absent a range label), so `empty:tw-hidden` collapses it.
    -->
    @if (hasFilters()) {
      <div #filterChips class="tw-flex tw-items-center tw-gap-2">
        <ng-content
          select="bit-filter-menu, bit-filter-toggle, bit-filter-divider"
        ></ng-content>
        <!--
          Hidden by class, not `@if`: a changed item set drops the overflow list's cached widths
          and flashes the row expanded. `tw-hidden` survives its measurement reveal.
        -->
        <button
          bitOverflowItem
          [class.tw-hidden]="!appliedCount()"
          id="bit-table-toolbar_button_clear-all"
          bitButton
          buttonType="subtleGhost"
          size="small"
          type="button"
          startIcon="bwi-clear"
          (click)="clearAll()"
        >
          {{ "clearAll" | i18n }}
        </button>
      </div>
    }
    @if (showCount()) {
      <!-- Not an overflow item: its width is reserved, so the row collapses before it is crowded out. -->
      <span
        bitOverflowTrigger
        alwaysShow
        data-testid="table-toolbar-count"
        class="tw-ms-auto tw-whitespace-nowrap tw-text-sm tw-tabular-nums tw-text-fg-body-subtle"
      >
        @if (rangeParts(); as parts) {
          <!-- No whitespace between the parts: it would render as spaces. -->
          {{ parts.before
          }}<span class="tw-font-semibold tw-text-fg-heading">{{
            parts.range
          }}</span
          >{{ parts.after }}
        } @else {
          {{ "itemCount" | i18n: itemCount() }}
        }
      </span>
    }
  </div>
  <!-- Collapsed, a single row of just the active filters, overflowing behind a "+N" chip. -->
  @if (collapsed() && activeFilters().length) {
    <div #activeChipRow [class]="activeFilterRowClasses()">
      <bit-chip-group
        class="tw-block"
        dismissible
        [chips]="activeChipItems()"
        (chipDismiss)="clearChip($event)"
      ></bit-chip-group>
    </div>
  }
</div>

`````
