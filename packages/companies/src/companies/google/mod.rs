use jobdesk_job_pipeline::{Company, CompanyJobSource};
use std::sync::Arc;
mod provider;
pub(crate) fn source() -> Arc<dyn CompanyJobSource> { Arc::new(provider::GoogleProvider::new()) }
crate::companies::integration!(GoogleIntegration, Company::Google, "https://www.google.com/about/careers/applications/jobs/results/", "custom", source());
