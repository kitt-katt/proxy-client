use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("sing-box error: {0}")]
    SingBox(String),

    #[error("Server error: {0}")]
    Server(String),

    #[error("Auth error: {0}")]
    Auth(String),

    #[error("Platform error: {0}")]
    Platform(String),

    #[error("Config error: {0}")]
    Config(String),

    #[error("Rules error: {0}")]
    Rules(String),

    #[error("Update error: {0}")]
    Update(String),
}

pub type Result<T> = std::result::Result<T, AppError>;