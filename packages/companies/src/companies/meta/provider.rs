use crate::providers::parsed;
use async_trait::async_trait;
use jobdesk_chrome::dump_dom_url_after;
use jobdesk_job_pipeline::http::{country_from_location, html_to_lines};
use jobdesk_job_pipeline::model::{is_relevant_title, Company, JobId, JobListing, ParsedJob, RawJob};
use jobdesk_job_pipeline::{CompanyJobSource, Error, ListOptions, Result};
use regex::Regex;
use std::sync::LazyLock;
const META_BASE: &str = "https://www.metacareers.com";
static JOB_LINK_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"/profile/job_details/(\d+)").unwrap());
static LOCATION_CANDIDATE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(?:Remote(?:\s*-\s*[A-Za-z .]+)?|[A-Z][A-Za-z.'-]+(?:\s+[A-Z][A-Za-z.'-]+){0,3}),\s*[A-Za-z][A-Za-z .'-]{1,40}(?:\s*,\s*[A-Za-z .'-]{1,40})?").unwrap());
#[derive(Debug)]
pub struct MetaProvider;
impl MetaProvider { pub fn new() -> Self { Self } }
#[async_trait]
impl CompanyJobSource for MetaProvider {
    fn company(&self) -> Company { Company::Meta }
    async fn list(&self, options: &ListOptions) -> Result<Vec<JobListing>> {
        let limit = options.limit.unwrap_or(usize::MAX);
        let (mut seen, mut listings, mut page) = (std::collections::HashSet::new(), Vec::new(), 1usize);
        loop {
            let url = format!("{META_BASE}/jobsearch?q=software%20engineer&location=United%20States&page={page}");
            let html = dump_dom_url_after(&url, Some("document.querySelectorAll('a[href*=\"/profile/job_details/\"]').length > 0"), 15000).map_err(|error| Error::Api(error.to_string()))?;
            let captures: Vec<(String, usize, usize)> = JOB_LINK_RE.captures_iter(&html).filter_map(|captures| {
                let matched = captures.get(0)?;
                Some((captures.get(1)?.as_str().to_string(), matched.start(), matched.end()))
            }).collect();
            let mut new_ids = 0usize;
            for (id, start, end) in captures {
                if !seen.insert(id.clone()) { continue; }
                new_ids += 1;
                let snippet = &html[start.saturating_sub(700)..(end + 1000).min(html.len())];
                if is_obviously_non_us(snippet) { continue; }
                if let Some(title) = meta_title_in_snippet(&html, &id) {
                    if !is_relevant_title(&title) { continue; }
                }
                listings.push(JobListing { company: Company::Meta, listing_url: format!("{META_BASE}/profile/job_details/{id}"), id: JobId::try_new(id)?, title: None });
                if listings.len() >= limit { break; }
            }
            page += 1;
            if new_ids == 0 || listings.len() >= limit { break; }
        }
        listings.truncate(limit);
        Ok(listings)
    }
    async fn fetch(&self, job: &JobListing) -> Result<RawJob> {
        let body = dump_dom_url_after(&job.listing_url, Some("document.body && document.body.innerText.includes('Back to Jobs')"), 15000).map_err(|error| Error::Api(error.to_string()))?;
        Ok(RawJob::text(body, "text/html"))
    }
    fn parse(&self, job: &JobListing, raw: &RawJob) -> Result<ParsedJob> {
        let lines = html_to_lines(&raw.body);
        let start = lines.iter().position(|line| line == "Back to Jobs").ok_or_else(|| Error::Api("Meta page has no job detail marker".to_string()))?;
        let title = lines.get(start + 1).cloned().ok_or_else(|| Error::Api("Meta job has no title".to_string()))?;
        let location = lines.get(start + 2).cloned();
        let department = lines.get(start + 3).cloned();
        let description_start = lines.iter().enumerate().skip(start + 1).find(|(_, line)| line.as_str() == "Apply now").map(|(index, _)| index + 1).unwrap_or(start + 4);
        let description_end = lines.iter().enumerate().skip(description_start).find(|(_, line)| line.as_str() == "About Meta").map(|(index, _)| index).unwrap_or(lines.len());
        let description = lines[description_start..description_end].join("\n");
        if description.trim().is_empty() { return Err(Error::Api("Meta job has no description".to_string())); }
        Ok(parsed(title, description, job.listing_url.clone(), Some("Meta".to_string()), department, location.as_deref().and_then(country_from_location)))
    }
}
const KNOWN_NON_US_REGIONS: &str = "united kingdom|canada|india|poland|germany|france|ireland|singapore|australia|japan|china|hong kong|taiwan|korea|south korea|israel|netherlands|spain|italy|brazil|mexico|argentina|switzerland|sweden|norway|denmark|finland|czech republic|czechia|romania|ukraine|estonia|portugal|belgium|austria|united arab emirates|new zealand|philippines|vietnam|indonesia|malaysia|turkey|nigeria|kenya|south africa";
fn looks_like_non_us_country(region: &str) -> bool {
    let lower = region.trim().to_ascii_lowercase();
    KNOWN_NON_US_REGIONS.split('|').any(|country| lower == country)
}
fn is_obviously_non_us(snippet: &str) -> bool {
    let (mut has_us, mut has_non_us) = (false, false);
    for candidate in LOCATION_CANDIDATE_RE.find_iter(snippet) {
        match country_from_location(candidate.as_str()).as_deref() {
            Some("United States") => has_us = true,
            Some(region) if looks_like_non_us_country(region) => has_non_us = true,
            _ => {}
        }
    }
    has_non_us && !has_us
}
fn meta_title_in_snippet(html: &str, id: &str) -> Option<String> {
    let pattern = format!(r#"(?is)<a[^>]*job_details/{}[^>]*>(.*?)</a>"#, regex::escape(id));
    let captures = Regex::new(&pattern).ok()?.captures(html)?;
    let text = html_to_lines(captures.get(1)?.as_str()).join(" ");
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}
