WebAssembly bindings for `mts`, generated with [wasm-bindgen](https://rustwasm.github.io/wasm-bindgen/).

Building and smoke-testing locally:

```
cargo install wasm-pack
rustup target add wasm32-unknown-unknown

cd bindings/wasm
wasm-pack build --target nodejs
node smoke-test.mjs
```

`--target nodejs` produces a CommonJS package in `pkg/` that works directly under plain Node (`require`, or `import` from ESM/TypeScript via Node's CJS interop) with no bundler needed — the right choice for a TS backend. See `../../PUBLISHING.md` for publishing `pkg/` to npm.
