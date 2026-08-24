use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn compress(input: &[u8]) -> Result<Vec<u8>, JsError> {
    compression_lib::compress(input).map_err(|e| JsError::new(&e.to_string()))
}

#[wasm_bindgen]
pub fn decompress(input: &[u8]) -> Result<Vec<u8>, JsError> {
    compression_lib::decompress(input).map_err(|e| JsError::new(&e.to_string()))
}

#[wasm_bindgen(js_name = compressString)]
pub fn compress_string(input: &str) -> Result<Vec<u8>, JsError> {
    compress(input.as_bytes())
}

#[wasm_bindgen(js_name = decompressToString)]
pub fn decompress_to_string(input: &[u8]) -> Result<String, JsError> {
    let bytes = decompress(input)?;
    String::from_utf8(bytes).map_err(|e| JsError::new(&e.to_string()))
}
