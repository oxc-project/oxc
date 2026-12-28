---
name: insta-snapshots
description: Review and update pending Rust Insta snapshots non-interactively. Skip Vitest snapshots and reports written directly by conformance runners.
---

# Insta snapshots

Insta snapshots can capture successful output as well as diagnostics. Check which runner produced the file. [Coverage](../../../tasks/coverage/README.md) also uses `.snap` for reports it writes directly, and [transform conformance](../../../tasks/transform_conformance/README.md) writes `.snap.md` reports.

Run the affected test, then list pending snapshots with `cargo insta pending-snapshots`. Compare each relevant `.snap.new` with the existing `.snap` if present. Fix unexpected output in the implementation before accepting changes.

For each intended change, copy the path from `pending-snapshots` to distinguish snapshots with the same name. Use the CLI instead of interactive review or manual edits.

```bash
cargo insta accept --snapshot <reviewed-snapshot-path>
```

To limit both commands to one crate, pass its manifest path, for example `--manifest-path crates/oxc_semantic/Cargo.toml`. Leave unrelated pending snapshots untouched.

After accepting, inspect the snapshot diff and rerun the affected test. Finish with the intended `.snap` updates and no task-generated `.snap.new` files left pending. Updating snapshots does not itself call for a commit.
