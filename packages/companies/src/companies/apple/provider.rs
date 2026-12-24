use crate::providers::parsed;
use async_trait::async_trait;
use jobdesk_job_pipeline::http::{client, country_from_parts, get_text, is_us_location, level_from_title};
use jobdesk_job_pipeline::model::{is_relevant_job, Company, JobId, JobListing, ParsedJob, RawJob};
use jobdesk_job_pipeline::{CompanyJobSource, Error, ListOptions, Result};
use serde::Deserialize;
const APPLE_BASE: &str = "https://jobs.apple.com";
#[derive(Debug)]
pub struct AppleProvider;
impl AppleProvider { pub fn new() -> Self { Self } }
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct SearchResponse { res: SearchResults }
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct SearchResults { #[serde(default, rename = "searchResults")] search_results: Vec<SearchResult> }
#[derive(Debug, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct SearchResult { id: String, position_id: String, posting_title: String, transformed_posting_title: String, locations: Vec<Location>, team: Option<SearchTeam> }
#[derive(Debug, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct SearchTeam { team_name: String }
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct DetailResponse { res: Job }
#[derive(Debug, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Job { posting_title: String, description: String, responsibilities: String, minimum_qualifications: String, preferred_qualifications: String, job_summary: String, team_names: Vec<String>, locations: Vec<Location>, high_job_title: String, low_job_title: String }
#[derive(Debug, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct Location { name: String, city: String, country_name: String }
fn location_country(location: &Location) -> Option<String> { country_from_parts(&location.country_name, &location.name, &location.city) }
fn locations_are_us(locations: &[Location]) -> bool {
    locations.iter().any(|location| location_country(location).as_deref() == Some("United States") || is_us_location(&format!("{}, {}", location.city, location.name)))
}
#[async_trait]
impl CompanyJobSource for AppleProvider {
    fn company(&self) -> Company { Company::Apple }
    async fn list(&self, options: &ListOptions) -> Result<Vec<JobListing>> {
        let limit = options.limit.unwrap_or(usize::MAX);
        let (mut listings, mut seen, mut page) = (Vec::new(), std::collections::HashSet::new(), 1usize);
        loop {
            let payload = serde_json::json!({
                "query": "",
                "filters": { "keywords": ["software engineer"], "locations": ["postLocation-USA"] },
                "page": page,
                "locale": "en-us",
                "sort": "",
                "format": { "longDate": "MMMM D, YYYY", "mediumDate": "MMM D, YYYY" }
            });
            let response: SearchResponse = client().post(format!("{APPLE_BASE}/api/v1/search")).json(&payload).send().await?.error_for_status()?.json().await?;
            let returned = response.res.search_results.len();
            for result in response.res.search_results {
                let id = if result.position_id.is_empty() { result.id.split('-').next().unwrap_or_default().to_string() } else { result.position_id };
                if id.is_empty() || !seen.insert(id.clone()) { continue; }
                let url = if result.transformed_posting_title.is_empty() { format!("{APPLE_BASE}/en-us/details/{id}") } else { format!("{APPLE_BASE}/en-us/details/{id}/{}", result.transformed_posting_title) };
                if !result.locations.is_empty() && !locations_are_us(&result.locations) { continue; }
                let department = result.team.as_ref().map(|team| team.team_name.as_str()).filter(|name| !name.trim().is_empty());
                if !is_relevant_job(&result.posting_title, department) { continue; }
                listings.push(JobListing { company: Company::Apple, id: JobId::try_new(id)?, listing_url: url, title: (!result.posting_title.is_empty()).then_some(result.posting_title) });
                if listings.len() >= limit { break; }
            }
            page += 1;
            if returned == 0 || listings.len() >= limit { break; }
        }
        Ok(listings)
    }
    async fn fetch(&self, job: &JobListing) -> Result<RawJob> {
        Ok(RawJob::text(get_text(client(), &format!("{APPLE_BASE}/api/v1/jobDetails/{}", job.id)).await?, "application/json"))
    }
    fn parse(&self, job: &JobListing, raw: &RawJob) -> Result<ParsedJob> {
        let data = serde_json::from_str::<DetailResponse>(&raw.body)?.res;
        let title = if data.posting_title.is_empty() { job.title.clone().ok_or_else(|| Error::Api("Apple job has no title".to_string()))? } else { data.posting_title };
        let description = [data.job_summary.as_str(), data.description.as_str(), data.responsibilities.as_str(), data.minimum_qualifications.as_str(), data.preferred_qualifications.as_str()].iter().map(|part| part.trim()).filter(|part| !part.is_empty()).collect::<Vec<_>>().join("\n\n");
        if description.is_empty() { return Err(Error::Api("Apple job has no description".to_string())); }
        let mut out = parsed(title, description, job.listing_url.clone(), (!data.team_names.is_empty()).then(|| data.team_names.join(", ")), data.team_names.first().cloned(), apple_country(&data.locations));
        out.level = apple_level(&data.low_job_title, &data.high_job_title).or_else(|| level_from_title(&out.title));
        Ok(out)
    }
}
fn apple_country(locations: &[Location]) -> Option<String> {
    let mut fallback = None;
    for location in locations {
        let country = location_country(location);
        if country.as_deref() == Some("United States") { return country; }
        if fallback.is_none() { fallback = country; }
    }
    fallback
}
fn apple_level(low: &str, high: &str) -> Option<String> {
    match (ict_level(low), ict_level(high)) {
        (Some(low), Some(high)) if low != high => Some(format!("{low}-{high}")),
        (Some(level), _) | (_, Some(level)) => Some(level),
        _ => None,
    }
}
fn ict_level(title: &str) -> Option<String> {
    let index = title.find("ICT")?;
    let digits: String = title[index + 3..].chars().take_while(|character| character.is_ascii_digit()).collect();
    (!digits.is_empty()).then(|| format!("ICT{digits}"))
}
