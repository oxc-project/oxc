# Input

`````html
@defer (on viewport({trigger: t,rootMargin: '10px'}); prefetch when isReady&&loaded) {
  <p>x</p>
}
@defer (on viewport({
    trigger: t,
  }); hydrate on hover) {
  <p>x</p>
}
@defer (on   idle ,timer( 500ms ) ;prefetch   on  interaction( btn ),; hydrate   never) {
  <p>x</p>
}

`````

# Output

## `{}`

`````html
@defer (on viewport({ trigger: t, rootMargin: "10px" }); prefetch when isReady && loaded) {
  <p>x</p>
}
@defer (
  on viewport({
    trigger: t,
  });
  hydrate on hover
) {
  <p>x</p>
}
@defer (on idle, timer(500ms); prefetch on interaction(btn); hydrate   never) {
  <p>x</p>
}

`````
