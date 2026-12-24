use jobdesk_job_pipeline::{Company, CompanyJobSource, ProviderRegistry};
use std::collections::BTreeMap;
use std::sync::Arc;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompanyLifecycle { Draft, Verified, Disabled }
impl CompanyLifecycle {
    pub fn as_str(self) -> &'static str {
        match self { CompanyLifecycle::Draft => "draft", CompanyLifecycle::Verified => "verified", CompanyLifecycle::Disabled => "disabled" }
    }
}
#[derive(Debug, Clone, Copy)]
pub struct CompanyMetadata {
    pub slug: &'static str,
    pub display_name: &'static str,
    pub careers_url: &'static str,
    pub ats: &'static str,
}
pub trait CompanyIntegration: Send + Sync {
    fn company(&self) -> Company;
    fn metadata(&self) -> CompanyMetadata;
    fn lifecycle(&self) -> CompanyLifecycle;
    fn job_source(&self) -> Arc<dyn CompanyJobSource>;
}
#[derive(Clone, Default)]
pub struct CompanyRegistry { integrations: BTreeMap<Company, Arc<dyn CompanyIntegration>> }
impl CompanyRegistry {
    pub fn all() -> Self {
        let mut registry = Self::default();
        registry.register(Arc::new(crate::companies::anthropic::AnthropicIntegration));
        registry.register(Arc::new(crate::companies::amazon::AmazonIntegration));
        registry.register(Arc::new(crate::companies::apple::AppleIntegration));
        registry.register(Arc::new(crate::companies::databricks::DatabricksIntegration));
        registry.register(Arc::new(crate::companies::datadog::DatadogIntegration));
        registry.register(Arc::new(crate::companies::epicgames::EpicGamesIntegration));
        registry.register(Arc::new(crate::companies::google::GoogleIntegration));
        registry.register(Arc::new(crate::companies::meta::MetaIntegration));
        registry.register(Arc::new(crate::companies::netflix::NetflixIntegration));
        registry.register(Arc::new(crate::companies::openai::OpenAIIntegration));
        registry.register(Arc::new(crate::companies::reddit::RedditIntegration));
        registry
    }
    pub fn runtime() -> Self {
        let mut registry = Self::default();
        for integration in Self::all().integrations.values() {
            if integration.lifecycle() == CompanyLifecycle::Verified { registry.register(integration.clone()); }
        }
        registry
    }
    pub fn register(&mut self, integration: Arc<dyn CompanyIntegration>) {
        self.integrations.insert(integration.company(), integration);
    }
    pub fn integration(&self, company: Company) -> Option<Arc<dyn CompanyIntegration>> {
        self.integrations.get(&company).cloned()
    }
    pub fn companies(&self) -> Vec<Company> { self.integrations.keys().copied().collect() }
    pub fn job_source(&self, company: Company) -> Option<Arc<dyn CompanyJobSource>> {
        self.integration(company).map(|item| item.job_source())
    }
    pub fn provider_registry(&self) -> ProviderRegistry {
        let mut providers = ProviderRegistry::default();
        for integration in self.integrations.values() { providers.register(integration.job_source()); }
        providers
    }
}
