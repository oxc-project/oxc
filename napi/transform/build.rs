fn main() {
    let mut options = napi_build::SetupOptions::new();

    if std::env::var("TARGET").as_deref() == Ok("wasm32-wasip1") {
        options = options.wasi_stack_size(5 * 1024 * 1024);
        // Must match `napi.wasm.threadlessInitialMemory` in `package.json` (128 pages).
        // `malloc` never uses pages between the linked minimum and the loader's initial memory.
        println!("cargo::rustc-link-arg=--initial-memory={}", 128 * 64 * 1024);
    }

    napi_build::setup_with(options);
}
