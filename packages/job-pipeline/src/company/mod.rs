use crate::model::{Company, JobListing, ParsedJob, RawJob};
use crate::Result;
use async_trait::async_trait;
use std::collections::BTreeMap;
use std::sync::Arc;
#[derive(Debug, Clone, Default)]
pub struct ListOptions { pub limit: Option<usize> }
#[async_trait]
pub trait CompanyJobSource: Send + Sync {
    fn company(&self) -> Company;
    async fn list(&self, options: &ListOptions) -> Result<Vec<JobListing>>;
    async fn fetch(&self, job: &JobListing) -> Result<RawJob>;
    fn parse(&self, job: &JobListing, raw: &RawJob) -> Result<ParsedJob>;
    fn keep_parsed(&self, _parsed: &ParsedJob) -> bool { true }
}
#[derive(Clone, Default)]
pub struct ProviderRegistry { providers: BTreeMap<Company, Arc<dyn CompanyJobSource>> }
impl ProviderRegistry {
    pub fn register(&mut self, provider: Arc<dyn CompanyJobSource>) { self.providers.insert(provider.company(), provider); }
    pub fn get(&self, company: Company) -> Option<Arc<dyn CompanyJobSource>> { self.providers.get(&company).cloned() }
    pub fn for_company(&self, company: Option<Company>) -> Vec<Arc<dyn CompanyJobSource>> {
        match company { Some(company) => self.get(company).into_iter().collect(), None => self.providers.values().cloned().collect() }
    }
    pub fn is_empty(&self) -> bool { self.providers.is_empty() }
}
