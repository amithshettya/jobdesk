use jobdesk_job_pipeline::{Company, CompanyJobSource};
use std::sync::Arc;
pub(crate) fn source() -> Arc<dyn CompanyJobSource> { crate::providers::greenhouse::source(Company::EpicGames, "epicgames") }
crate::companies::integration!(EpicGamesIntegration, Company::EpicGames, "https://boards.greenhouse.io/epicgames", "greenhouse", source());
