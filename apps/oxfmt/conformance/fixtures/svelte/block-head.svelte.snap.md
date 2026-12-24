# Input

`````svelte
{#if $organization?.$id && !$organization?.billingPlanDetails.usage && $readOnly && !hideRoutes.includes(page.url.pathname)}
  <p>x</p>
{/if}
<div>
  {#if someOtherVeryLongCondition}
    <p>a</p>
  {:else if someOtherVeryLongCondition && anotherVeryLongConditionName && yetAnotherConditionName && x}
    <p>b</p>
  {/if}
  {#each someVeryLongCollectionName as { value: itemValue, title, disabled, content, level } (itemValue)}
    <p>{title}</p>
  {/each}
  {#await fetchSomethingWithAVeryLongFunctionName(argumentNumberOne, argumentNumberTwo, three) then value}
    <p>{value}</p>
  {:catch { someVeryLongPropertyName, anotherVeryLongPropertyName, yetAnotherPropertyName, moreProps }}
    <p>e</p>
  {/await}
  {#key someVeryLongIdentifierName + anotherVeryLongIdentifierName // comment
  }
    <p>c</p>
  {/key}
  <div>
    <span class="text-foreground-alt some-more-classes">{openBracket}{closeBracket}</span>{#if !isLast}<span class="text-foreground-alt">,</span>{/if}
  </div>
</div>
{#each xs // c
  as x (x.id // d
)}
  <p>{x}</p>
{/each}
{#await p // c
  then v}
  <p>{v}</p>
{/await}
{#if /a/.test(b) // c
}
  <p>x</p>
{/if}
<span>{(/a/.test(b)) // c
}</span>

`````

# Output

## `{"svelte":{}}`

`````svelte
{#if
  $organization?.$id &&
  !$organization?.billingPlanDetails.usage &&
  $readOnly &&
  !hideRoutes.includes(page.url.pathname)
}
  <p>x</p>
{/if}
<div>
  {#if someOtherVeryLongCondition}
    <p>a</p>
  {:else if
    someOtherVeryLongCondition && anotherVeryLongConditionName && yetAnotherConditionName && x
  }
    <p>b</p>
  {/if}
  {#each
    someVeryLongCollectionName as { value: itemValue, title, disabled, content, level } (itemValue)
  }
    <p>{title}</p>
  {/each}
  {#await
    fetchSomethingWithAVeryLongFunctionName(argumentNumberOne, argumentNumberTwo, three) then value
  }
    <p>{value}</p>
  {:catch
    { someVeryLongPropertyName, anotherVeryLongPropertyName, yetAnotherPropertyName, moreProps }
  }
    <p>e</p>
  {/await}
  {#key
    someVeryLongIdentifierName + anotherVeryLongIdentifierName // comment
  }
    <p>c</p>
  {/key}
  <div>
    <span class="text-foreground-alt some-more-classes">{openBracket}{closeBracket}</span>{#if
      !isLast
    }
      <span class="text-foreground-alt">,</span>
    {/if}
  </div>
</div>
{#each
  xs // c
   as x (x.id // d
  )
}
  <p>{x}</p>
{/each}
{#await
  p // c
   then v
}
  <p>{v}</p>
{/await}
{#if
  /a/.test(b) // c
}
  <p>x</p>
{/if}
<span>
  {
    (/a/).test(b) // c
  }
</span>

`````
