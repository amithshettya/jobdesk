use std::path::{Path, PathBuf};
use thiserror::Error;
pub type Result<T> = std::result::Result<T, Error>;
#[derive(Debug, Error)]
pub enum Error {
    #[error("not implemented yet: {0}")] NotImplemented(&'static str),
    #[error("unsupported company: {0}")] UnsupportedCompany(String),
    #[error("invalid job id: {0}")] InvalidJobId(String),
    #[error("i/o error at {path}: {source}")] Io { path: PathBuf, #[source] source: std::io::Error },
    #[error("invalid TOML at {path}: {source}")] TomlDe { path: PathBuf, #[source] source: toml::de::Error },
    #[error("could not serialize JSON: {0}")] Json(#[from] serde_json::Error),
    #[error("database error: {0}")] Database(String),
    #[error("score {0} is outside the allowed range 0..=100")] InvalidScore(u16),
    #[error("job not found: {company}/{job_id}")] JobNotFound { company: String, job_id: String },
    #[error("http error: {0}")] Http(#[from] reqwest::Error),
    #[error("upstream API error: {0}")] Api(String),
    #[error("configuration error: {0}")] Config(String),
}
impl From<rusqlite::Error> for Error {
    fn from(value: rusqlite::Error) -> Self { Self::Database(value.to_string()) }
}
impl Error {
    pub(crate) fn io(path: impl AsRef<Path>, source: std::io::Error) -> Self { Self::Io { path: path.as_ref().to_path_buf(), source } }
    pub(crate) fn toml_de(path: impl AsRef<Path>, source: toml::de::Error) -> Self { Self::TomlDe { path: path.as_ref().to_path_buf(), source } }
}
