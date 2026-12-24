use jobdesk_job_pipeline::{Company, CompanyJobSource};
use std::sync::Arc;
mod provider;
pub(crate) fn source() -> Arc<dyn CompanyJobSource> { Arc::new(provider::MetaProvider::new()) }
crate::companies::integration!(MetaIntegration, Company::Meta, "https://www.metacareers.com/jobs", "custom", source());
