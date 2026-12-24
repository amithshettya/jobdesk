use jobdesk_job_pipeline::{Company, CompanyJobSource};
use std::sync::Arc;
mod provider;
pub(crate) fn source() -> Arc<dyn CompanyJobSource> { Arc::new(provider::OpenAIProvider::new()) }
crate::companies::integration!(OpenAIIntegration, Company::OpenAI, "https://openai.com/careers/search", "ashby", source());
