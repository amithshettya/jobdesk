use crate::providers::parsed;
use async_trait::async_trait;
use jobdesk_job_pipeline::http::{client, country_from_parts, get_text, html_to_lines, is_us_location};
use jobdesk_job_pipeline::model::{is_relevant_job, Company, JobId, JobListing, ParsedJob, RawJob};
use jobdesk_job_pipeline::{CompanyJobSource, Error, ListOptions, Result};
use serde::Deserialize;
use serde_json::Value;
const OPENAI_BOARD_API: &str = "https://api.ashbyhq.com/posting-api/job-board/openai";
const OPENAI_JOB_BASE: &str = "https://jobs.ashbyhq.com/openai";
#[derive(Debug)]
pub struct OpenAIProvider;
impl OpenAIProvider { pub fn new() -> Self { Self } }
#[derive(Debug, Deserialize, Default)]
struct BoardResponse { jobs: Vec<AshbyJob> }
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct AshbyJob { id: String, title: String, department: String, location: String, #[serde(rename = "secondaryLocations")] secondary_locations: Vec<AshbyLocation>, address: Option<AshbyAddress>, #[serde(rename = "jobUrl")] job_url: String }
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct AshbyLocation { location: String, address: Option<AshbyAddress> }
#[derive(Debug, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct AshbyAddress { postal_address: AshbyPostalAddress }
#[derive(Debug, Deserialize, Default)]
#[serde(default, rename_all = "camelCase")]
struct AshbyPostalAddress { address_locality: String, address_region: String, address_country: String }
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct JobPostingLd { title: String, description: String, #[serde(rename = "jobLocation")] job_location: Value }
#[derive(Debug, Deserialize, Default)]
struct JobLocation { address: Address }
#[derive(Debug, Deserialize, Default)]
#[serde(default)]
struct Address { #[serde(rename = "addressLocality")] address_locality: String, #[serde(rename = "addressRegion")] address_region: String, #[serde(rename = "addressCountry")] address_country: String }
#[async_trait]
impl CompanyJobSource for OpenAIProvider {
    fn company(&self) -> Company { Company::OpenAI }
    async fn list(&self, options: &ListOptions) -> Result<Vec<JobListing>> {
        let limit = options.limit.unwrap_or(usize::MAX);
        let response: BoardResponse = client().get(OPENAI_BOARD_API).send().await?.error_for_status()?.json().await?;
        let (mut listings, mut seen) = (Vec::new(), std::collections::HashSet::new());
        for job in response.jobs {
            if job.id.is_empty() || !seen.insert(job.id.clone()) || !ashby_job_is_us(&job) { continue; }
            let department = (!job.department.trim().is_empty()).then_some(job.department.as_str());
            if !is_relevant_job(&job.title, department) { continue; }
            let url = if job.job_url.is_empty() { format!("{OPENAI_JOB_BASE}/{}", job.id) } else { job.job_url };
            listings.push(JobListing { company: Company::OpenAI, id: JobId::try_new(job.id)?, listing_url: url, title: (!job.title.is_empty()).then_some(job.title) });
            if listings.len() >= limit { break; }
        }
        Ok(listings)
    }
    async fn fetch(&self, job: &JobListing) -> Result<RawJob> {
        let url = if job.listing_url.is_empty() { format!("{OPENAI_JOB_BASE}/{}", job.id) } else { job.listing_url.clone() };
        Ok(RawJob::text(get_text(client(), &url).await?, "text/html"))
    }
    fn parse(&self, job: &JobListing, raw: &RawJob) -> Result<ParsedJob> {
        let ld: JobPostingLd = parse_json_ld(&raw.body)?;
        let title = if ld.title.is_empty() { job.title.clone().ok_or_else(|| Error::Api("OpenAI job has no title".to_string()))? } else { ld.title };
        let description = html_to_lines(&ld.description).join("\n");
        if description.trim().is_empty() { return Err(Error::Api("OpenAI job has no description".to_string())); }
        let country = job_location_country(&ld.job_location);
        let domain = app_data_posting(&raw.body).and_then(|posting| posting.get("departmentName").or_else(|| posting.get("departmentExternalName")).and_then(Value::as_str).map(str::trim).filter(|value| !value.is_empty()).map(str::to_string));
        Ok(parsed(title, description, job.listing_url.clone(), None, domain, country))
    }
}
fn ashby_address_country(address: &Option<AshbyAddress>) -> Option<String> {
    let postal = &address.as_ref()?.postal_address;
    country_from_parts(&postal.address_country, &postal.address_region, &postal.address_locality)
}
fn ashby_job_is_us(job: &AshbyJob) -> bool {
    if is_us_location(&job.location) || ashby_address_country(&job.address).as_deref() == Some("United States") { return true; }
    job.secondary_locations.iter().any(|location| is_us_location(&location.location) || ashby_address_country(&location.address).as_deref() == Some("United States"))
}
fn locations_from_json_ld(value: &Value) -> Vec<JobLocation> {
    match value {
        Value::Array(items) => items.iter().filter_map(|item| serde_json::from_value::<JobLocation>(item.clone()).ok()).collect(),
        Value::Object(_) => serde_json::from_value::<JobLocation>(value.clone()).ok().into_iter().collect(),
        _ => Vec::new(),
    }
}
fn job_location_country(value: &Value) -> Option<String> {
    let mut fallback = None;
    for location in locations_from_json_ld(value) {
        let address = &location.address;
        let country = country_from_parts(&address.address_country, &address.address_region, &address.address_locality);
        if country.as_deref() == Some("United States") { return country; }
        if fallback.is_none() { fallback = country; }
    }
    fallback
}
fn parse_json_ld(html: &str) -> Result<JobPostingLd> {
    let start = html.find("application/ld+json").ok_or_else(|| Error::Api("OpenAI job page has no JSON-LD block".to_string()))?;
    let after_marker = &html[start..];
    let open = after_marker.find('>').ok_or_else(|| Error::Api("OpenAI JSON-LD block has no opening tag end".to_string()))?;
    let rest = &after_marker[open + 1..];
    let end = rest.find("</script>").ok_or_else(|| Error::Api("OpenAI JSON-LD block is not closed".to_string()))?;
    serde_json::from_str(&rest[..end]).map_err(Error::from)
}
fn app_data_posting(html: &str) -> Option<Value> {
    let start = html.find("window.__appData")?;
    let rest = &html[start..];
    let json_start = rest.find('=')? + 1;
    let mut deserializer = serde_json::Deserializer::from_str(&rest[json_start..]);
    let app: Value = Value::deserialize(&mut deserializer).ok()?;
    app.get("posting").cloned()
}
