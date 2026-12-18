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
Each benchmark runs in its own process (`--test --exact <name>`) under `seabed-inscount`, so the counts are
deterministic. The benchmarks are built with criterion2's `callgrind` feature, which marks each benchmark's routine,
so a count covers one iteration of the routine without its setup. Test mode runs the routine once unmarked first, so
one-time work such as CPU feature detection stays out of the count, and counts match across CPUs. Seabed compares
each PR with its base, comments on the PR, and keeps the history at
<https://oxc-seabed.void.app/repos/oxc-project/oxc>. In a native GitHub stack, every PR is counted and compared
with the PR below it, so each PR's comment shows only its own changes.

To reproduce a count on Linux, install `seabed-inscount` from its
[release](https://github.com/oxc-project/seabed/releases/tag/inscount-v0.3.0), then:

```sh
bench=$(cargo build --release -p oxc_benchmark --bench parser --no-default-features \
  --features compiler,criterion2/callgrind --message-format=json \
  | jq -r 'select(.reason == "compiler-artifact" and .target.kind == ["bench"]) | .executable')
"$bench" --list # Downloads the inputs first, so they stay out of the count.
seabed-inscount -- "$bench" --test --exact parser/react.development.js
```

`valgrind --tool=callgrind --instr-atstart=no "$bench" --test --exact parser/react.development.js` counts the same
routine. Its total is higher, because it also counts code in shared libraries such as libc.
