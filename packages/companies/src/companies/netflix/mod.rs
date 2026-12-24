use jobdesk_job_pipeline::{Company, CompanyJobSource};
use std::sync::Arc;
mod provider;
pub(crate) fn source() -> Arc<dyn CompanyJobSource> { Arc::new(provider::NetflixProvider::new()) }
crate::companies::integration!(NetflixIntegration, Company::Netflix, "https://explore.jobs.netflix.net/careers", "custom", source());
