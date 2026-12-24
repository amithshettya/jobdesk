#![forbid(unsafe_code)]
mod companies;
mod providers;
mod registry;

pub use registry::{CompanyIntegration, CompanyLifecycle, CompanyMetadata, CompanyRegistry};
