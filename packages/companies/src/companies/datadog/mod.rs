use jobdesk_job_pipeline::{Company, CompanyJobSource};
use std::sync::Arc;
pub(crate) fn source() -> Arc<dyn CompanyJobSource> { crate::providers::greenhouse::source(Company::Datadog, "datadog") }
crate::companies::integration!(DatadogIntegration, Company::Datadog, "https://boards.greenhouse.io/datadog", "greenhouse", source());
