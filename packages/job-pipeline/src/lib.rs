#![forbid(unsafe_code)]
pub mod company;
pub mod config;
pub mod error;
pub mod http;
pub mod model;
pub mod pipeline;
pub mod rating;
pub mod retry;
pub mod store;
pub use config::Config;
pub use error::{Error, Result};
pub use model::{CandidateProfile, Company, JobId, JobListing, ParsedJob, ScoredJob, Rating, RawJob, Role};
pub use company::{CompanyJobSource, ListOptions, ProviderRegistry};
pub use pipeline::{Pipeline, RunOptions, RunReport, Stage};
pub use store::{CompanyCounts, PendingApplication, Store, StoredJob};
