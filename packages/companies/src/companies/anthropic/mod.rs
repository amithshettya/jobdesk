use jobdesk_job_pipeline::{Company, CompanyJobSource};
use std::sync::Arc;
pub(crate) fn source() -> Arc<dyn CompanyJobSource> { crate::providers::greenhouse::source(Company::Anthropic, "anthropic") }
crate::companies::integration!(AnthropicIntegration, Company::Anthropic, "https://boards.greenhouse.io/anthropic", "greenhouse", source());
