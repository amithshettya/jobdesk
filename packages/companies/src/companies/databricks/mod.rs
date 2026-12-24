use jobdesk_job_pipeline::{Company, CompanyJobSource};
use std::sync::Arc;
pub(crate) fn source() -> Arc<dyn CompanyJobSource> { crate::providers::greenhouse::source(Company::Databricks, "databricks") }
crate::companies::integration!(DatabricksIntegration, Company::Databricks, "https://boards.greenhouse.io/databricks", "greenhouse", source());
