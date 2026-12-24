use thiserror::Error;
#[derive(Debug, Error)]
pub enum BrowserError {
    #[error("chrome error: {0}")] Chrome(String),
    #[error("invalid input: {0}")] InvalidInput(String),
    #[error("json error: {0}")] Json(#[from] serde_json::Error),
    #[error("i/o error: {0}")] Io(#[from] std::io::Error),
}
