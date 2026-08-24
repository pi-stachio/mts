use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn compress(input: &[u8]) -> Result<Vec<u8>, JsError> {
    compression_lib::compress(input).map_err(|e| JsError::new(&e.to_string()))
}

#[wasm_bindgen]
pub fn decompress(input: &[u8]) -> Result<Vec<u8>, JsError> {
    compression_lib::decompress(input).map_err(|e| JsError::new(&e.to_string()))
}
