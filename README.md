# mts

**M**ake **T**hings **S**maller — a small, dependency-light compression library written in Rust, with one-line bindings for TypeScript/Node and Kotlin/Android.

[![CI](https://github.com/pi-stachio/mts/actions/workflows/ci.yml/badge.svg)](https://github.com/pi-stachio/mts/actions/workflows/ci.yml)
[![npm](https://img.shields.io/npm/v/mts-wasm.svg)](https://www.npmjs.com/package/mts-wasm)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

## How it works

LZ77 finds repeated byte sequences in a 32 KiB window, then Huffman coding entropy-codes the result. `compress`/`decompress` (`src/pipeline.rs`) run both stages as a single pipeline, and never inflate an input by more than 1 byte — if compression wouldn't help, the data is stored raw instead.

The `huffman` and `lz77` modules are also public individually, for anyone who wants the raw primitives.

## Usage from Rust

```rust
let packed = compression_lib::compress(data)?;
let original = compression_lib::decompress(&packed)?;
```

## Usage from TypeScript / Node

```
npm install mts-wasm
```

```ts
import { compress, decompress, compressString, decompressToString } from "mts-wasm";

const packed = compress(new TextEncoder().encode("hello world"));

// or, for strings directly:
const packedText = compressString("hello world");
const text = decompressToString(packedText);
```

See [`bindings/wasm/`](bindings/wasm/) for how the package is built.

## Usage from Kotlin / Android

```kotlin
// build.gradle.kts
implementation("com.mts:mts:0.1.0")
```

```kotlin
import com.mts.compress
import com.mts.decompress

val packed = compress(data)
```

See [`bindings/kotlin/`](bindings/kotlin/) for how the AAR is built.

## Releasing

Releases are cut by pushing a tag; CI builds, tests, and publishes automatically. See [`PUBLISHING.md`](PUBLISHING.md).

## Roadmap

- Terminal/file CLI (`mts compress <file>`)
- Better compression ratio: separate literal/distance Huffman alphabets, lazy matching

## License

[MIT](LICENSE)
