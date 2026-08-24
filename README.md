A Compression library written in Rust.

mts - Make Things Smaller

huffman works standalone on any byte stream.

lz77 also works standalone. It produces Tokens; `compress`/`decompress` (see below) serialize those to/from bytes as part of the combined pipeline.

lz77 and Huffman are combined into a single `compress`/`decompress` pipeline (`src/pipeline.rs`) for competitive compression ratio. The individual `huffman` and `lz77` modules are still public for anyone who wants the raw primitives.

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

See `bindings/wasm/` for how the package is built.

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

See `bindings/kotlin/` for how the AAR is built, and `PUBLISHING.md` for release steps.

ToDo:
Make it able to run on a file from terminal.
