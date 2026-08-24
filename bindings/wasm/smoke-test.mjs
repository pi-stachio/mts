import {
  compress,
  decompress,
  compressString,
  decompressToString,
} from "./pkg/mts_wasm.js";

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

const text = "hello world, hello world, hello world";
const packedString = compressString(text);
const restoredText = decompressToString(packedString);

if (restoredText !== text) {
  throw new Error("string roundtrip mismatch");
}

console.log(
  `string roundtrip ok: ${text.length} -> ${packedString.length} -> ${restoredText.length} chars`
);
