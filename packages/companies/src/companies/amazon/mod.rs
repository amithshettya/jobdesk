use jobdesk_job_pipeline::{Company, CompanyJobSource};
use std::sync::Arc;
mod provider;
pub(crate) fn source() -> Arc<dyn CompanyJobSource> { Arc::new(provider::AmazonProvider::new()) }
crate::companies::integration!(AmazonIntegration, Company::Amazon, "https://www.amazon.jobs/en/search", "custom", source());
