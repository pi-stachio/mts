import { compress, decompress } from "./pkg/mts_wasm.js";

const input = new TextEncoder().encode(
  "the quick brown fox jumps over the lazy dog. ".repeat(50)
);

const packed = compress(input);
const restored = decompress(packed);

if (Buffer.compare(Buffer.from(restored), Buffer.from(input)) !== 0) {
  throw new Error("roundtrip mismatch");
}

console.log(
  `roundtrip ok: ${input.length} -> ${packed.length} -> ${restored.length} bytes`
);
