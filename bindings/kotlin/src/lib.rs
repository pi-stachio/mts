uniffi::setup_scaffolding!();

#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum MtsError {
    #[error("{0}")]
    Failed(String),
}

impl From<compression_lib::CompressError> for MtsError {
    fn from(err: compression_lib::CompressError) -> Self {
        MtsError::Failed(err.to_string())
    }
}

#[uniffi::export]
pub fn compress(input: Vec<u8>) -> Result<Vec<u8>, MtsError> {
    Ok(compression_lib::compress(&input)?)
}

#[uniffi::export]
pub fn decompress(input: Vec<u8>) -> Result<Vec<u8>, MtsError> {
    Ok(compression_lib::decompress(&input)?)
}
