use thiserror::Error;

#[derive(Error, Debug)]
pub enum EngineError {
    #[error("network error: {0}")]
    Network(String),
    #[error("http status {0}")]
    HttpStatus(u16),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("database error: {0}")]
    Db(#[from] rusqlite::Error),
    #[error("invalid url: {0}")]
    InvalidUrl(String),
    #[error("server does not support resume and a partial file exists")]
    ResumeUnsupported,
    #[error("integrity check failed: expected {expected}, got {actual}")]
    Integrity { expected: String, actual: String },
    #[error("cancelled")]
    Cancelled,
    #[error("expired or invalid link: {0}")]
    ExpiredLink(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("{0}")]
    Other(String),
}

impl From<ureq::Error> for EngineError {
    fn from(e: ureq::Error) -> Self {
        EngineError::Network(e.to_string())
    }
}

pub type Result<T> = std::result::Result<T, EngineError>;
