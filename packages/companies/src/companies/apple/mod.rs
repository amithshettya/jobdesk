use jobdesk_job_pipeline::{Company, CompanyJobSource};
use std::sync::Arc;
mod provider;
pub(crate) fn source() -> Arc<dyn CompanyJobSource> { Arc::new(provider::AppleProvider::new()) }
crate::companies::integration!(AppleIntegration, Company::Apple, "https://jobs.apple.com/en-us/search", "custom", source());
