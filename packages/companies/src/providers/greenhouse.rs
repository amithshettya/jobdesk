use crate::providers::parsed;
use async_trait::async_trait;
use jobdesk_job_pipeline::http::{client, country_from_location, get_text, html_to_lines, is_us_location};
use jobdesk_job_pipeline::model::{is_relevant_job, Company, JobId, JobListing, ParsedJob, RawJob};
use jobdesk_job_pipeline::{CompanyJobSource, Error, ListOptions, Result};
use serde::Deserialize;
const GREENHOUSE_BOARD_BASE: &str = "https://boards-api.greenhouse.io/v1/boards";
const GREENHOUSE_JOB_BASE: &str = "https://job-boards.greenhouse.io";
#[derive(Debug)]
pub struct GreenhouseProvider { company: Company, board: &'static str }
impl GreenhouseProvider { pub fn new(company: Company, board: &'static str) -> Self { Self { company, board } } }
pub(crate) fn source(company: Company, board: &'static str) -> std::sync::Arc<dyn CompanyJobSource> { std::sync::Arc::new(GreenhouseProvider::new(company, board)) }
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct BoardResponse { jobs: Vec<BoardJob> }
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct BoardJob { id: serde_json::Value, title: String, absolute_url: String, location: Option<Location>, departments: Vec<Department> }
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct JobDetail { title: String, location: Option<Location>, absolute_url: String, content: String, departments: Vec<Department> }
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct Location { name: String }
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct Department { name: String }
fn id_string(value: &serde_json::Value) -> Option<String> { value.as_u64().map(|id| id.to_string()).or_else(|| value.as_str().map(str::to_string)) }
#[async_trait]
impl CompanyJobSource for GreenhouseProvider {
    fn company(&self) -> Company { self.company }
    async fn list(&self, options: &ListOptions) -> Result<Vec<JobListing>> {
        let limit = options.limit.unwrap_or(usize::MAX);
        let response: BoardResponse = client().get(format!("{GREENHOUSE_BOARD_BASE}/{}/jobs", self.board)).send().await?.error_for_status()?.json().await?;
        let (mut listings, mut seen) = (Vec::new(), std::collections::HashSet::new());
        for job in response.jobs {
            let Some(id) = id_string(&job.id) else { continue; };
            if !seen.insert(id.clone()) { continue; }
            let location = job.location.as_ref().map(|location| location.name.as_str()).unwrap_or("");
            if !is_us_location(location) { continue; }
            let department = job.departments.iter().map(|department| department.name.as_str()).find(|name| !name.trim().is_empty());
            if !is_relevant_job(&job.title, department) { continue; }
            let url = if job.absolute_url.is_empty() { format!("{GREENHOUSE_JOB_BASE}/{}/jobs/{id}", self.board) } else { job.absolute_url };
            listings.push(JobListing { company: self.company, id: JobId::try_new(id)?, listing_url: url, title: (!job.title.is_empty()).then_some(job.title) });
            if listings.len() >= limit { break; }
        }
        Ok(listings)
    }
    async fn fetch(&self, job: &JobListing) -> Result<RawJob> {
        Ok(RawJob::text(get_text(client(), &format!("{GREENHOUSE_BOARD_BASE}/{}/jobs/{}", self.board, job.id)).await?, "application/json"))
    }
    fn parse(&self, job: &JobListing, raw: &RawJob) -> Result<ParsedJob> {
        let detail: JobDetail = serde_json::from_str(&raw.body)?;
        let title = if detail.title.is_empty() { job.title.clone().ok_or_else(|| Error::Api(format!("{} job has no title", self.company)))? } else { detail.title };
        let decoded = html_escape::decode_html_entities(&detail.content);
        let description = html_to_lines(&decoded).join("\n");
        if description.trim().is_empty() { return Err(Error::Api(format!("{} job has no description", self.company))); }
        let location = detail.location.as_ref().map(|location| location.name.trim()).unwrap_or("");
        let country = country_from_location(location);
        let domain = detail.departments.iter().map(|department| department.name.trim()).find(|name| !name.is_empty()).map(str::to_string);
        let job_url = if detail.absolute_url.is_empty() { job.listing_url.clone() } else { detail.absolute_url };
        Ok(parsed(title, description, job_url, None, domain, country))
    }
}
