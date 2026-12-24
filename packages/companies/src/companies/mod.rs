macro_rules! integration {
    ($name:ident, $company:expr, $careers:expr, $ats:expr, $source:expr) => {
        pub struct $name;
        impl crate::registry::CompanyIntegration for $name {
            fn company(&self) -> jobdesk_job_pipeline::Company { $company }
            fn metadata(&self) -> crate::registry::CompanyMetadata {
                let company = $company;
                crate::registry::CompanyMetadata { slug: company.slug(), display_name: company.display_name(), careers_url: $careers, ats: $ats }
            }
            fn lifecycle(&self) -> crate::registry::CompanyLifecycle { crate::registry::CompanyLifecycle::Verified }
            fn job_source(&self) -> std::sync::Arc<dyn jobdesk_job_pipeline::CompanyJobSource> { $source }
        }
    };
}
pub(crate) use integration;
pub mod amazon;
pub mod anthropic;
pub mod apple;
pub mod databricks;
pub mod datadog;
pub mod epicgames;
pub mod google;
pub mod meta;
pub mod netflix;
pub mod openai;
pub mod reddit;
