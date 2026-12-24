use crate::model::CandidateProfile;
use crate::{Error, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    #[serde(alias = "user")] pub candidate: CandidateProfile,
    pub data: DataConfig,
    #[serde(alias = "rating")] pub scoring: ScoringConfig,
    pub archive: ArchiveConfig,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DataConfig { pub database: PathBuf }
impl Default for DataConfig {
    fn default() -> Self { Self { database: PathBuf::from("data/jobdesk.sqlite") } }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ScoringConfig {
    pub provider: String,
    pub model: String,
    pub base_url: String,
    pub api_key_env: String,
    pub max_tokens: u32,
    pub max_attempts: u32,
    pub retry_initial_ms: u64,
    pub retry_max_ms: u64,
}
impl Default for ScoringConfig {
    fn default() -> Self {
        Self { provider: "openrouter".to_string(), model: "mistralai/mistral-5-nano".to_string(), base_url: "https://openrouter.ai/api/v1".to_string(), api_key_env: "OPEN_ROUTER_API_KEY".to_string(), max_tokens: 4096, max_attempts: 5, retry_initial_ms: 500, retry_max_ms: 30_000 }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct ArchiveConfig { #[serde(alias = "after_days")] pub older_than_days: i64 }
impl Default for ArchiveConfig {
    fn default() -> Self { Self { older_than_days: 30 } }
}
impl Config {
    pub fn load(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let text = fs::read_to_string(path).map_err(|source| Error::io(path, source))?;
        toml::from_str(&text).map_err(|source| Error::toml_de(path, source))
    }
    pub fn load_or_default(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        match fs::read_to_string(path) {
            Ok(text) => toml::from_str(&text).map_err(|source| Error::toml_de(path, source)),
            Err(source) if source.kind() == ErrorKind::NotFound => Ok(Self::default()),
            Err(source) => Err(Error::io(path, source)),
        }
    }
}
