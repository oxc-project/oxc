// Remove environment variables which leak from the test runner into CLI processes spawned by tests:
//
// - `VP_VERSION` is set by `vp test`. The CLI loads configs in Vite+ mode when it is set.
//   Tests which cover Vite+ mode set it explicitly.
// - `NODE_PATH` is set by pnpm's `.bin` shim to the test runner's own `node_modules`.
//   It changes how Node.js resolves packages, and the hints in "module not found" errors.
delete process.env.VP_VERSION;
delete process.env.NODE_PATH;
