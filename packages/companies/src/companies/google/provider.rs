use crate::providers::parsed;
use async_trait::async_trait;
use jobdesk_job_pipeline::http::{client, country_from_location, html_to_lines, level_from_title};
use jobdesk_job_pipeline::model::{is_relevant_job, Company, JobId, JobListing, ParsedJob, RawJob};
use jobdesk_job_pipeline::{CompanyJobSource, Error, ListOptions, Result};
use regex::Regex;
use std::sync::LazyLock;
const GOOGLE_RESULTS: &str = "https://www.google.com/about/careers/applications/jobs/results";
static JOB_LINK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"jobs/results/(\d+)-([a-z0-9-]+)").unwrap());
#[derive(Debug)]
pub struct GoogleProvider;
impl GoogleProvider { pub fn new() -> Self { Self } }
#[async_trait]
impl CompanyJobSource for GoogleProvider {
    fn company(&self) -> Company { Company::Google }
    async fn list(&self, options: &ListOptions) -> Result<Vec<JobListing>> {
        let limit = options.limit.unwrap_or(usize::MAX);
        let (mut seen, mut listings, mut page) = (std::collections::HashSet::new(), Vec::new(), 1usize);
        loop {
            let page_string = page.to_string();
            let html = client().get(format!("{GOOGLE_RESULTS}/")).query(&[("location", "United States"), ("q", "software engineer"), ("page", page_string.as_str())]).send().await?.error_for_status()?.text().await?;
            let mut new_ids = 0usize;
            for captures in JOB_LINK_RE.captures_iter(&html) {
                let (id, slug) = (&captures[1], &captures[2]);
                if !seen.insert(id.to_string()) { continue; }
                new_ids += 1;
                listings.push(JobListing { company: Company::Google, id: JobId::try_new(id)?, listing_url: format!("{GOOGLE_RESULTS}/{id}-{slug}"), title: Some(slug.replace('-', " ")) });
            }
            page += 1;
            if new_ids == 0 || listings.len() >= limit { break; }
        }
        let mut kept = Vec::new();
        for listing in listings {
            if !is_relevant_job(listing.title.as_deref().unwrap_or(""), None) { continue; }
            kept.push(listing);
            if kept.len() >= limit { break; }
        }
        Ok(kept)
    }
    async fn fetch(&self, job: &JobListing) -> Result<RawJob> {
        Ok(RawJob::text(client().get(&job.listing_url).send().await?.error_for_status()?.text().await?, "text/html"))
    }
    fn parse(&self, job: &JobListing, raw: &RawJob) -> Result<ParsedJob> {
        let lines = html_to_lines(&raw.body);
        let start = lines.iter().rposition(|line| line == "Back to jobs search").ok_or_else(|| Error::Api("Google page has no job detail marker".to_string()))?;
        let end = lines.iter().enumerate().skip(start + 1).find(|(_, line)| line.starts_with("Follow Life at Google") || line.starts_with("Information collected and processed")).map(|(index, _)| index).unwrap_or(lines.len());
        let detail = &lines[start + 1..end];
        let title = detail.first().cloned().ok_or_else(|| Error::Api("Google job has no title".to_string()))?;
        let description = detail.join("\n");
        let location = detail.iter().position(|line| line == "place").and_then(|index| detail.get(index + 1)).cloned();
        let level = detail.iter().position(|line| line == "bar_chart").and_then(|index| detail.get(index + 1)).cloned().or_else(|| level_from_title(&title));
        let country = location.as_deref().and_then(country_from_location);
        let mut out = parsed(title, description, job.listing_url.clone(), None, None, country);
        out.level = level;
        Ok(out)
    }
    fn keep_parsed(&self, parsed: &ParsedJob) -> bool {
        parsed.country.as_deref().map_or(true, |country| country == "United States")
    }
}
