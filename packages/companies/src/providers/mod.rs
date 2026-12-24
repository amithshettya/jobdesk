pub mod greenhouse;
use jobdesk_job_pipeline::http::{level_from_title, min_experience_years};
use jobdesk_job_pipeline::model::{ParsedJob, Role};
pub(crate) fn parsed(title: String, description: String, job_url: String, product: Option<String>, domain: Option<String>, country: Option<String>) -> ParsedJob {
    ParsedJob { role: Role::normalize_title(&title), level: level_from_title(&title), min_experience_years: min_experience_years(&description), title, description, product, domain, country, job_url }
}
