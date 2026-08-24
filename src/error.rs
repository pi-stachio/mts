#[derive(Debug, thiserror::Error)]
pub enum CompressError {
    #[error("unexpected end of input")]
    UnexpectedEof,
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("corrupt data: {0}")]
    CorruptData(String),
}