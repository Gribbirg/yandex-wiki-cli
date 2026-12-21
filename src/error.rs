#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("failed to encode JSON")]
    Json(#[from] serde_json::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("{0}")]
    Usage(String),
    #[error("{0}")]
    Transport(String),
}
