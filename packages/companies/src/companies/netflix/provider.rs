use crate::providers::parsed;
use async_trait::async_trait;
use jobdesk_job_pipeline::http::{client, country_from_location, get_text, html_to_text, is_us_location};
use jobdesk_job_pipeline::model::{is_relevant_job, Company, JobId, JobListing, ParsedJob, RawJob};
use jobdesk_job_pipeline::{CompanyJobSource, Error, ListOptions, Result};
use serde::Deserialize;
const NETFLIX_API: &str = "https://explore.jobs.netflix.net/api/apply/v2/jobs";
const NETFLIX_HUMAN: &str = "https://explore.jobs.netflix.net/careers/job";
#[derive(Debug)]
pub struct NetflixProvider;
impl NetflixProvider { pub fn new() -> Self { Self } }
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct SearchResponse { positions: Vec<Position>, count: usize }
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct Position { id: i64, name: String, location: String, locations: Vec<String>, department: String, business_unit: String, #[serde(default, rename = "canonicalPositionUrl")] canonical_position_url: String }
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct Job { name: String, location: String, locations: Vec<String>, department: String, business_unit: String, job_description: String, #[serde(default, rename = "canonicalPositionUrl")] canonical_position_url: String }
#[async_trait]
impl CompanyJobSource for NetflixProvider {
    fn company(&self) -> Company { Company::Netflix }
    async fn list(&self, options: &ListOptions) -> Result<Vec<JobListing>> {
        const PAGE_SIZE: usize = 10;
        let limit = options.limit.unwrap_or(usize::MAX);
        let num = PAGE_SIZE.to_string();
        let (mut listings, mut seen, mut start) = (Vec::new(), std::collections::HashSet::new(), 0usize);
        loop {
            let start_string = start.to_string();
            let response: SearchResponse = client().get(NETFLIX_API).query(&[("query", "software engineer"), ("domain", "netflix.com"), ("start", start_string.as_str()), ("num", num.as_str())]).send().await?.error_for_status()?.json().await?;
            let (total, returned, mut new_ids) = (response.count, response.positions.len(), 0usize);
            for position in response.positions {
                if position.id == 0 { continue; }
                let id = position.id.to_string();
                if !seen.insert(id.clone()) { continue; }
                new_ids += 1;
                let location_text = position_locations(&position.location, &position.locations);
                if !is_us_location(&location_text) { continue; }
                let department = if position.department.trim().is_empty() { position.business_unit.as_str() } else { position.department.as_str() };
                if !is_relevant_job(&position.name, (!department.trim().is_empty()).then_some(department)) { continue; }
                let url = if position.canonical_position_url.is_empty() { format!("{NETFLIX_HUMAN}/{}", position.id) } else { position.canonical_position_url };
                listings.push(JobListing { company: Company::Netflix, id: JobId::try_new(id)?, listing_url: url, title: (!position.name.is_empty()).then_some(position.name) });
            }
            start += returned;
            if returned == 0 || new_ids == 0 || (total > 0 && start >= total) || listings.len() >= limit { break; }
        }
        listings.truncate(limit);
        Ok(listings)
    }
    async fn fetch(&self, job: &JobListing) -> Result<RawJob> {
        Ok(RawJob::text(get_text(client(), &format!("{NETFLIX_API}/{}", job.id)).await?, "application/json"))
    }
    fn parse(&self, job: &JobListing, raw: &RawJob) -> Result<ParsedJob> {
        let data: Job = serde_json::from_str(&raw.body)?;
        let title = if data.name.is_empty() { job.title.clone().ok_or_else(|| Error::Api("Netflix job has no title".to_string()))? } else { data.name };
        let description_body = html_to_text(&data.job_description);
        let description = format!("Title: {title}\nLocation: {}\nDepartment: {}\nBusiness unit: {}\n\n{}", data.location, data.department, data.business_unit, description_body).trim().to_string();
        let location_text = position_locations(&data.location, &data.locations);
        let product = (!data.business_unit.is_empty()).then_some(data.business_unit);
        let domain = (!data.department.is_empty()).then_some(data.department);
        let job_url = if data.canonical_position_url.is_empty() { job.listing_url.clone() } else { data.canonical_position_url };
        Ok(parsed(title, description, job_url, product, domain, country_from_location(&location_text)))
    }
}
fn position_locations(location: &str, locations: &[String]) -> String {
    let mut parts: Vec<&str> = Vec::new();
    if !location.trim().is_empty() { parts.push(location.trim()); }
    for item in locations {
        let item = item.trim();
        if !item.is_empty() && !parts.contains(&item) { parts.push(item); }
    }
    parts.join("; ")
}
