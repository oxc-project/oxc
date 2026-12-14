# Benchmark

See https://codspeed.io/oxc-project/oxc

## Locally

```sh
# On PR branch
cargo bench -p oxc_benchmark --bench parser -- --save-baseline pr
git checkout main
cargo bench -p oxc_benchmark --bench parser -- --save-baseline main
critcmp # via `cargo binstall critcmp`
```

## Instruction counts

CI also counts the instructions each benchmark executes with [Seabed](https://github.com/oxc-project/seabed).
Each benchmark runs once in its own process (`--test --exact <name>`) under `seabed-inscount`, so the counts are
deterministic. Seabed compares a PR with its base on `main`, comments on the PR, and keeps the history at
<https://oxc-seabed.void.app/repos/oxc-project/oxc>.

To reproduce a count on Linux, install `seabed-inscount` from its
[release](https://github.com/oxc-project/seabed/releases/tag/inscount-v0.1.0), then:

```sh
bench=$(cargo build --release -p oxc_benchmark --bench parser --no-default-features --features compiler \
  --message-format=json | jq -r 'select(.reason == "compiler-artifact" and .target.kind == ["bench"]) | .executable')
"$bench" --list # Downloads the inputs first, so they stay out of the count.
setarch "$(uname -m)" -R seabed-inscount -- "$bench" --test --exact parser/react.development.js
```
