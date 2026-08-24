mod bitio;
mod error;
pub mod huffman;
pub mod lz77;
mod pipeline;

pub use error::CompressError;
pub use pipeline::{compress, decompress};