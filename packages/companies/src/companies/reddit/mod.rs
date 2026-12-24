use jobdesk_job_pipeline::{Company, CompanyJobSource};
use std::sync::Arc;
pub(crate) fn source() -> Arc<dyn CompanyJobSource> { crate::providers::greenhouse::source(Company::Reddit, "reddit") }
crate::companies::integration!(RedditIntegration, Company::Reddit, "https://boards.greenhouse.io/reddit", "greenhouse", source());
