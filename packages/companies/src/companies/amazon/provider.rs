use crate::providers::parsed;
use async_trait::async_trait;
use jobdesk_job_pipeline::http::{client, country_from_location, get_text, html_to_lines, is_us_location, page_title};
use jobdesk_job_pipeline::model::{is_relevant_job, Company, JobId, JobListing, ParsedJob, RawJob};
use jobdesk_job_pipeline::{CompanyJobSource, Error, ListOptions, Result};
use serde::Deserialize;
const AMAZON_BASE_URL: &str = "https://www.amazon.jobs";
const AMAZON_SEARCH_URL: &str = "https://www.amazon.jobs/en/search.json";
#[derive(Debug)]
pub struct AmazonProvider;
impl AmazonProvider { pub fn new() -> Self { Self } }
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct SearchResponse { jobs: Vec<AmazonJob>, hits: usize }
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct AmazonJob { id: String, id_icims: String, title: String, job_path: String, description: String, country_code: String, location: String, normalized_location: String, city: String, state: String, job_category: String, job_family: String }
#[async_trait]
impl CompanyJobSource for AmazonProvider {
    fn company(&self) -> Company { Company::Amazon }
    async fn list(&self, options: &ListOptions) -> Result<Vec<JobListing>> {
        const PAGE_SIZE: usize = 100;
        let limit = options.limit.unwrap_or(usize::MAX);
        let (mut listings, mut seen, mut offset) = (Vec::new(), std::collections::HashSet::new(), 0usize);
        loop {
            let (page_size, offset_string) = (PAGE_SIZE.to_string(), offset.to_string());
            let response: SearchResponse = client().get(AMAZON_SEARCH_URL)
                .query(&[("base_query", "software engineer"), ("result_limit", page_size.as_str()), ("offset", offset_string.as_str()), ("sort", "recent"), ("country", "USA")])
                .send().await?.error_for_status()?.json().await?;
            let (hits, returned, mut new_ids) = (response.hits, response.jobs.len(), 0usize);
            for job in response.jobs {
                let id = if job.id_icims.is_empty() { job.id.clone() } else { job.id_icims.clone() };
                if !seen.insert(id.clone()) { continue; }
                new_ids += 1;
                if id.is_empty() || job.description.is_empty() || job.job_path.is_empty() || amazon_job_is_us(&job) == Some(false) { continue; }
                let department = if job.job_category.trim().is_empty() { job.job_family.as_str() } else { job.job_category.as_str() };
                if !is_relevant_job(&job.title, (!department.trim().is_empty()).then_some(department)) { continue; }
                listings.push(JobListing { company: Company::Amazon, id: JobId::try_new(id)?, listing_url: format!("{AMAZON_BASE_URL}{}", job.job_path), title: Some(job.title) });
            }
            offset += returned;
            if returned == 0 || new_ids == 0 || (hits > 0 && offset >= hits) || listings.len() >= limit { break; }
        }
        listings.truncate(limit);
        Ok(listings)
    }
    async fn fetch(&self, job: &JobListing) -> Result<RawJob> {
        Ok(RawJob::text(get_text(client(), &job.listing_url).await?, "text/html"))
    }
    fn parse(&self, job: &JobListing, raw: &RawJob) -> Result<ParsedJob> {
        let lines = html_to_lines(&raw.body);
        let title = page_title(&raw.body).and_then(|title| title.split(" - Job ID:").next().map(str::to_string)).or_else(|| job.title.clone()).ok_or_else(|| Error::Api("Amazon page has no title".to_string()))?;
        let description = section(&lines, "Description", "Amazon is an equal opportunity").ok_or_else(|| Error::Api("Amazon page has no description".to_string()))?;
        let details = lines.iter().position(|line| line == "Job details");
        let country = details.and_then(|index| lines.get(index + 1)).and_then(|location| country_from_location(location));
        let domain = details.and_then(|index| lines.get(index + 2)).cloned();
        Ok(parsed(title, description, job.listing_url.clone(), None, domain, country))
    }
}
fn amazon_job_is_us(job: &AmazonJob) -> Option<bool> {
    let country_code = job.country_code.trim();
    if !country_code.is_empty() { return Some(is_us_location(country_code)); }
    let mut parts = Vec::new();
    for value in [job.location.as_str(), job.normalized_location.as_str()] {
        let value = value.trim();
        if !value.is_empty() && !parts.contains(&value) { parts.push(value); }
    }
    let text = if parts.is_empty() { format!("{}, {}", job.city.trim(), job.state.trim()) } else { parts.join("; ") };
    if text.trim().trim_matches(',').trim().is_empty() { None } else { Some(is_us_location(&text)) }
}
fn section(lines: &[String], start: &str, end_prefix: &str) -> Option<String> {
    let start_index = lines.iter().position(|line| line == start)?;
    let end_index = lines.iter().enumerate().skip(start_index + 1).find(|(_, line)| line.starts_with(end_prefix)).map(|(index, _)| index).unwrap_or(lines.len());
    let body = lines[start_index..end_index].join("\n");
    (!body.trim().is_empty()).then_some(body)
}
