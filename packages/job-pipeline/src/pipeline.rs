use crate::company::{CompanyJobSource, ListOptions, ProviderRegistry};
use crate::config::Config;
use crate::model::{Company, JobId, JobListing, ParsedJob, ScoredJob};
use crate::rating::{JobScorer, RatingInput};
use crate::retry::RetryPolicy;
use crate::store::Store;
use crate::{Error, Result};
use chrono::{Duration, Utc};
use std::fmt;
use std::str::FromStr;
use std::sync::Arc;
use tokio::task::JoinSet;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage { ListJobs, FetchJobPages, ParseJobs, ScoreJobs, ArchiveOldJobs, All }
impl Stage {
    pub const fn as_str(self) -> &'static str {
        match self { Stage::ListJobs => "list-jobs", Stage::FetchJobPages => "fetch-job-pages", Stage::ParseJobs => "parse-jobs", Stage::ScoreJobs => "score-jobs", Stage::ArchiveOldJobs => "archive-old-jobs", Stage::All => "all" }
    }
}
impl fmt::Display for Stage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(self.as_str()) }
}
impl FromStr for Stage {
    type Err = Error;
    fn from_str(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "list-jobs" | "list" => Ok(Stage::ListJobs),
            "fetch-job-pages" | "fetch" => Ok(Stage::FetchJobPages),
            "parse-jobs" | "parse" => Ok(Stage::ParseJobs),
            "score-jobs" | "rate" => Ok(Stage::ScoreJobs),
            "archive-old-jobs" | "archive" => Ok(Stage::ArchiveOldJobs),
            "all" => Ok(Stage::All),
            other => Err(Error::Config(format!("unknown stage '{other}', expected list-jobs|fetch-job-pages|parse-jobs|score-jobs|archive-old-jobs|all"))),
        }
    }
}
pub const MAX_STAGE_LIMIT: usize = 100;
#[derive(Debug, Clone)]
pub struct RunOptions { pub stage: Stage, pub company: Option<Company>, pub limit: Option<usize>, pub job_id: Option<JobId> }
impl RunOptions {
    pub fn validate(&self) -> Result<()> {
        if let Some(limit) = self.limit {
            if limit == 0 || limit > MAX_STAGE_LIMIT { return Err(Error::Config(format!("limit must be between 1 and {MAX_STAGE_LIMIT}"))); }
        }
        if self.job_id.is_some() && matches!(self.stage, Stage::ListJobs | Stage::ArchiveOldJobs) {
            return Err(Error::Config(format!("job_id is not valid for stage {}", self.stage.as_str())));
        }
        Ok(())
    }
}
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RunReport { pub processed: usize, pub skipped: usize, pub failed: usize }
impl RunReport {
    fn merge(&mut self, other: RunReport) { self.processed += other.processed; self.skipped += other.skipped; self.failed += other.failed; }
}
#[derive(Clone)]
pub struct Pipeline {
    store: Store,
    providers: ProviderRegistry,
    config: Config,
    rater: Option<Arc<dyn JobScorer>>,
    log_sink: Option<Arc<dyn Fn(String) + Send + Sync>>,
}
impl Pipeline {
    pub fn new(store: Store, providers: ProviderRegistry, config: Config, rater: Option<Arc<dyn JobScorer>>) -> Self {
        Self { store, providers, config, rater, log_sink: None }
    }
    pub fn with_log_sink(mut self, sink: Arc<dyn Fn(String) + Send + Sync>) -> Self { self.log_sink = Some(sink); self }
    fn log(&self, message: impl Into<String>) { if let Some(sink) = &self.log_sink { sink(message.into()); } }
    pub async fn run(&self, options: &RunOptions) -> Result<RunReport> {
        if options.stage == Stage::ArchiveOldJobs { return self.run_archive(options); }
        self.log(format!("Stage {} started for {}", options.stage, options.company.map(|company| company.display_name().to_string()).unwrap_or_else(|| "all companies".to_string())));
        let providers = self.providers_for(options)?;
        let mut tasks = JoinSet::new();
        for provider in providers {
            let pipeline = self.clone();
            let (stage, limit, job_id) = (options.stage, options.limit, options.job_id.clone());
            tasks.spawn(async move { pipeline.run_company(provider, stage, limit, job_id).await });
        }
        let (mut report, mut first_error) = (RunReport::default(), None);
        while let Some(result) = tasks.join_next().await {
            match result {
                Ok(Ok(company_report)) => report.merge(company_report),
                Ok(Err(error)) => { if first_error.is_none() { first_error = Some(error); } }
                Err(error) => { if first_error.is_none() { first_error = Some(Error::Api(format!("pipeline task failed: {error}"))); } }
            }
        }
        if let Some(error) = first_error { return Err(error); }
        Ok(report)
    }
    async fn run_company(self, provider: Arc<dyn CompanyJobSource>, stage: Stage, limit: Option<usize>, job_id: Option<JobId>) -> Result<RunReport> {
        match stage {
            Stage::ListJobs => self.run_list_company(&provider, limit).await,
            Stage::FetchJobPages => self.run_fetch_company(&provider, limit, job_id.as_ref()).await,
            Stage::ParseJobs => self.run_parse_company(&provider, limit, job_id.as_ref()).await,
            Stage::ScoreJobs => self.run_score_company(&provider, limit, job_id.as_ref()).await,
            Stage::All => {
                let mut report = self.run_list_company(&provider, limit).await?;
                report.merge(self.run_fetch_company(&provider, limit, job_id.as_ref()).await?);
                report.merge(self.run_parse_company(&provider, limit, job_id.as_ref()).await?);
                report.merge(self.run_score_company(&provider, limit, job_id.as_ref()).await?);
                Ok(report)
            }
            Stage::ArchiveOldJobs => unreachable!(),
        }
    }
    async fn run_list_company(&self, provider: &Arc<dyn CompanyJobSource>, limit: Option<usize>) -> Result<RunReport> {
        let company = provider.company();
        let mut report = RunReport::default();
        self.log(format!("Listing jobs for {company}"));
        let listings = provider.list(&ListOptions { limit }).await?;
        let mut added = 0usize;
        for listing in listings {
            if limit_reached(added, limit) { break; }
            if listing.company != company { report.failed += 1; continue; }
            if self.store.insert_listing(company, &listing.id, &listing.listing_url, Utc::now())? { added += 1; report.processed += 1; } else { report.skipped += 1; }
        }
        self.log(format!("Listed {company}: processed {}, skipped {}, failed {}", report.processed, report.skipped, report.failed));
        Ok(report)
    }
    async fn run_fetch_company(&self, provider: &Arc<dyn CompanyJobSource>, limit: Option<usize>, job_id: Option<&JobId>) -> Result<RunReport> {
        let company = provider.company();
        let mut report = RunReport::default();
        let policy = RetryPolicy::default();
        let pending = match job_id { Some(job_id) => self.store.pending_single(company, job_id, "fetch")?.into_iter().collect(), None => self.store.pending_fetch(company, limit)? };
        self.log(format!("Fetching {} pending jobs for {company}", pending.len()));
        for job in pending {
            match policy.run(|_attempt| provider.fetch(&job)).await {
                Ok(raw) => { self.store.write_raw(company, &job.id, &raw, Utc::now())?; report.processed += 1; self.log(format!("Fetched {company}/{}", job.id)); }
                Err(error) => { report.failed += 1; self.log(format!("Fetch failed {company}/{}: {error}", job.id)); }
            }
        }
        Ok(report)
    }
    async fn run_parse_company(&self, provider: &Arc<dyn CompanyJobSource>, limit: Option<usize>, job_id: Option<&JobId>) -> Result<RunReport> {
        let company = provider.company();
        let mut report = RunReport::default();
        let pending = match job_id { Some(job_id) => self.store.pending_single(company, job_id, "parse")?.into_iter().collect(), None => self.store.pending_parse(company, limit)? };
        self.log(format!("Parsing {} fetched jobs for {company}", pending.len()));
        for job in pending {
            match self.parse_job(provider, company, &job)? {
                ParsedOutcome::Parsed(_) => report.processed += 1,
                ParsedOutcome::Skipped => report.skipped += 1,
                ParsedOutcome::Failed => report.failed += 1,
            }
        }
        Ok(report)
    }
    fn parse_job(&self, provider: &Arc<dyn CompanyJobSource>, company: Company, job: &JobListing) -> Result<ParsedOutcome> {
        let raw = match self.store.read_raw(company, &job.id) {
            Ok(raw) => raw,
            Err(error) => { self.log(format!("Cannot read raw {company}/{}: {error}", job.id)); return Ok(ParsedOutcome::Failed); }
        };
        match provider.parse(job, &raw) {
            Ok(parsed) if !provider.keep_parsed(&parsed) => { self.store.archive_job(company, &job.id, Utc::now())?; self.log(format!("Skipped non-US {company}/{}", job.id)); Ok(ParsedOutcome::Skipped) }
            Ok(parsed) => { self.store.write_parsed(company, &job.id, &parsed, Utc::now())?; self.log(format!("Parsed {company}/{}", job.id)); Ok(ParsedOutcome::Parsed(parsed)) }
            Err(error) => { self.log(format!("Parse failed {company}/{}: {error}", job.id)); Ok(ParsedOutcome::Failed) }
        }
    }
    async fn run_score_company(&self, provider: &Arc<dyn CompanyJobSource>, limit: Option<usize>, job_id: Option<&JobId>) -> Result<RunReport> {
        let Some(rater) = self.rater.as_ref() else { return Err(Error::NotImplemented("rating stage requires an LLM adapter")); };
        let company = provider.company();
        let policy = RetryPolicy { max_attempts: self.config.scoring.max_attempts, initial_delay: std::time::Duration::from_millis(self.config.scoring.retry_initial_ms), max_delay: std::time::Duration::from_millis(self.config.scoring.retry_max_ms), multiplier: 2.0 };
        let mut report = RunReport::default();
        let pending = match job_id { Some(job_id) => self.store.pending_single(company, job_id, "score")?.into_iter().collect(), None => self.store.pending_score(company, limit)? };
        self.log(format!("Scoring {} parsed jobs for {company}", pending.len()));
        for job in pending {
            let parsed = if let Some(parsed) = self.store.read_parsed_job(company, &job.id)? { parsed } else {
                match self.parse_job(provider, company, &job)? {
                    ParsedOutcome::Parsed(parsed) => parsed,
                    ParsedOutcome::Skipped => { report.skipped += 1; continue; }
                    ParsedOutcome::Failed => { report.failed += 1; continue; }
                }
            };
            let input = RatingInput { company, job: parsed, profile: self.config.candidate.clone() };
            let rating = match policy.run(|_attempt| rater.rate(&input)).await {
                Ok(rating) => rating,
                Err(error) => { report.failed += 1; self.log(format!("Scoring failed {company}/{}: {error}", job.id)); continue; }
            };
            if let Err(error) = rating.validate() { report.failed += 1; self.log(format!("Scoring rejected {company}/{}: {error}", job.id)); continue; }
            let rated = ScoredJob::from_parsed(input.job, rating, Utc::now());
            self.store.write_rating(company, &job.id, &rated)?;
            report.processed += 1;
            self.log(format!("Scored {company}/{}: {}", job.id, rated.score));
        }
        Ok(report)
    }
    fn run_archive(&self, options: &RunOptions) -> Result<RunReport> {
        let now = Utc::now();
        let cutoff = now - Duration::days(self.config.archive.older_than_days.max(0));
        let jobs = self.store.active_jobs(options.company)?;
        let mut report = RunReport { skipped: jobs.len(), ..RunReport::default() };
        for job in jobs {
            if job.rated.as_ref().is_some_and(|rated| rated.rated_at <= cutoff) {
                self.store.archive_job(job.company, &job.job_id, now)?;
                report.processed += 1;
                report.skipped -= 1;
            }
        }
        Ok(report)
    }
    fn providers_for(&self, options: &RunOptions) -> Result<Vec<Arc<dyn CompanyJobSource>>> {
        let providers = self.providers.for_company(options.company);
        if providers.is_empty() {
            if let Some(company) = options.company { return Err(Error::UnsupportedCompany(company.slug().to_string())); }
            return Err(Error::Config("no company providers are registered".to_string()));
        }
        Ok(providers)
    }
}
enum ParsedOutcome { Parsed(ParsedJob), Skipped, Failed }
fn limit_reached(count: usize, limit: Option<usize>) -> bool { limit.is_some_and(|limit| count >= limit) }
