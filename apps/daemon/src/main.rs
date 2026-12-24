use axum::body::Bytes;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use jobdesk_companies::CompanyRegistry;
use jobdesk_job_pipeline::{Company as DiscoveryCompany, Config as DiscoveryConfig, JobId as DiscoveryJobId, Pipeline, RunOptions, Stage, Store};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::str::FromStr;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::Arc;
use tokio::sync::mpsc;
struct DaemonState {
    companies: CompanyRegistry,
    discovery_store: Store,
    pipeline_run: std::sync::Mutex<PipelineRunStatus>,
    next_run: AtomicU64,
    active_events: AtomicUsize,
    list_tx: mpsc::UnboundedSender<StageEvent>,
    fetch_tx: mpsc::UnboundedSender<StageEvent>,
    parse_tx: mpsc::UnboundedSender<StageEvent>,
    rate_tx: mpsc::UnboundedSender<StageEvent>,
    archive_tx: mpsc::UnboundedSender<ArchiveEvent>,
}
#[derive(Clone)]
struct StageEvent { company: DiscoveryCompany, chain: bool, limit: Option<usize>, job_id: Option<DiscoveryJobId> }
struct ArchiveEvent { company: Option<DiscoveryCompany>, older_than_days: i64 }
type SharedState = Arc<DaemonState>;
#[derive(Debug, Clone, Serialize, Default)]
struct PipelineRunStatus {
    id: u64,
    company: Option<String>,
    status: String,
    stage: String,
    processed: usize,
    failed: usize,
    #[serde(skip_serializing_if = "Option::is_none")] limit: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")] job_id: Option<String>,
    message: Option<String>,
    logs: Vec<String>,
}
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let bind = env_or("JOBDESK_BIND", "127.0.0.1:4173");
    let discovery_config = DiscoveryConfig::load_or_default("job-pipeline.toml")?;
    let database = std::env::var("JOBDESK_DB").map(PathBuf::from).unwrap_or(discovery_config.data.database);
    let discovery_store = Store::open(&database)?;
    let (list_tx, list_rx) = mpsc::unbounded_channel();
    let (fetch_tx, fetch_rx) = mpsc::unbounded_channel();
    let (parse_tx, parse_rx) = mpsc::unbounded_channel();
    let (rate_tx, rate_rx) = mpsc::unbounded_channel();
    let (archive_tx, archive_rx) = mpsc::unbounded_channel();
    let state = Arc::new(DaemonState {
        companies: CompanyRegistry::runtime(), discovery_store, pipeline_run: std::sync::Mutex::new(PipelineRunStatus::default()),
        next_run: AtomicU64::new(1), active_events: AtomicUsize::new(0), list_tx, fetch_tx, parse_tx, rate_tx, archive_tx,
    });
    let app = Router::new()
        .route("/", get(index))
        .route("/api/companies", get(list_companies))
        .route("/api/pipeline-runs", post(start_pipeline_run))
        .route("/api/pipeline-runs/latest", get(latest_pipeline_run))
        .route("/api/companies/{company}/run/{stage}", post(run_company_stage))
        .route("/api/archive", post(archive_jobs))
        .route("/api/jobs", get(list_jobs))
        .route("/api/pending", get(list_pending).post(add_pending))
        .route("/api/pending/{company}/{job_id}/status", post(set_pending_status))
        .with_state(state.clone());
    tokio::spawn(stage_worker(state.clone(), list_rx, Stage::ListJobs));
    tokio::spawn(stage_worker(state.clone(), fetch_rx, Stage::FetchJobPages));
    tokio::spawn(stage_worker(state.clone(), parse_rx, Stage::ParseJobs));
    tokio::spawn(stage_worker(state.clone(), rate_rx, Stage::ScoreJobs));
    tokio::spawn(archive_worker(state.clone(), archive_rx));
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    println!("jobdesk listening on http://{bind}");
    axum::serve(listener, app).await?;
    Ok(())
}
async fn index() -> Html<&'static str> { Html(jobdesk_dashboard::app_html()) }
#[derive(Serialize)]
struct CompanySummary { slug: String, name: String, active: i64, rated: i64 }
async fn list_companies(State(state): State<SharedState>) -> Result<Json<Vec<CompanySummary>>, ApiError> {
    let by_company: HashMap<_, _> = state.discovery_store.company_counts()?.into_iter().map(|count| (count.company.slug().to_string(), (count.active, count.rated))).collect();
    let list = state.companies.companies().into_iter().map(|company| {
        let (active, rated) = by_company.get(company.slug()).copied().unwrap_or((0, 0));
        CompanySummary { slug: company.slug().to_string(), name: company.display_name().to_string(), active, rated }
    }).collect();
    Ok(Json(list))
}
#[derive(Deserialize, Default)]
struct PipelineRunRequest { company: Option<String>, limit: Option<usize>, job_id: Option<String> }
fn send_stage_event(state: &SharedState, stage: Stage, company: DiscoveryCompany, chain: bool, limit: Option<usize>, job_id: Option<DiscoveryJobId>) -> Result<(), ApiError> {
    if stage == Stage::ArchiveOldJobs { return Err(ApiError::bad_request("use archive endpoint")); }
    let event = StageEvent { company, chain: chain || stage == Stage::All, limit, job_id };
    state.active_events.fetch_add(1, Ordering::SeqCst);
    let sent = match stage {
        Stage::ListJobs | Stage::All => state.list_tx.send(event),
        Stage::FetchJobPages => state.fetch_tx.send(event),
        Stage::ParseJobs => state.parse_tx.send(event),
        Stage::ScoreJobs => state.rate_tx.send(event),
        Stage::ArchiveOldJobs => unreachable!(),
    };
    if sent.is_err() { state.active_events.fetch_sub(1, Ordering::SeqCst); return Err(ApiError::bad_request("pipeline worker unavailable")); }
    Ok(())
}
fn finish_event(state: &SharedState) {
    if state.active_events.fetch_sub(1, Ordering::SeqCst) == 1 {
        let mut pipeline_run = state.pipeline_run.lock().unwrap();
        if pipeline_run.status == "running" { pipeline_run.status = "completed".to_string(); pipeline_run.stage = "done".to_string(); pipeline_run.logs.push("Run complete.".to_string()); }
    }
}
fn begin_run(state: &SharedState, company: Option<DiscoveryCompany>, stage: &str, log: String, limit: Option<usize>, job_id: Option<String>) -> Result<(), ApiError> {
    let mut pipeline_run = state.pipeline_run.lock().unwrap();
    if pipeline_run.status == "running" || pipeline_run.status == "queued" { return Err(ApiError::conflict("a run is already active")); }
    let id = state.next_run.fetch_add(1, Ordering::SeqCst);
    *pipeline_run = PipelineRunStatus { id, company: company.map(|value| value.slug().to_string()), status: "running".to_string(), stage: stage.to_string(), processed: 0, failed: 0, limit, job_id, message: None, logs: vec![log] };
    Ok(())
}
fn queue_run(state: &SharedState, company: Option<DiscoveryCompany>, stage: Stage, limit: Option<usize>, job_id: Option<DiscoveryJobId>) -> Result<PipelineRunStatus, ApiError> {
    let id_for_status = job_id.as_ref().map(|v| v.as_str().to_string());
    if stage != Stage::ArchiveOldJobs { RunOptions { stage, company: None, limit, job_id: job_id.clone() }.validate()?; }
    begin_run(state, company, stage.as_str(), format!("Queued {} run.", stage), limit, id_for_status)?;
    let companies: Vec<DiscoveryCompany> = match company { Some(company) => vec![company], None => DiscoveryCompany::ALL.to_vec() };
    for target in companies {
        let target_stage = if stage == Stage::All { Stage::ListJobs } else { stage };
        send_stage_event(state, target_stage, target, stage == Stage::All, limit, job_id.clone())?;
    }
    Ok(state.pipeline_run.lock().unwrap().clone())
}
async fn start_pipeline_run(State(state): State<SharedState>, Json(request): Json<PipelineRunRequest>) -> Result<Json<PipelineRunStatus>, ApiError> {
    let company = request.company.as_deref().map(DiscoveryCompany::from_str).transpose()?;
    let job_id = request.job_id.as_deref().map(DiscoveryJobId::try_new).transpose()?;
    Ok(Json(queue_run(&state, company, Stage::All, request.limit, job_id)?))
}
#[derive(Deserialize, Default)]
struct StageRunRequest { limit: Option<usize>, job_id: Option<String> }
async fn run_company_stage(State(state): State<SharedState>, Path((company, stage)): Path<(String, String)>, body: Bytes) -> Result<Json<PipelineRunStatus>, ApiError> {
    let company = DiscoveryCompany::from_str(&company)?;
    let stage = Stage::from_str(&stage)?;
    let request = if body.is_empty() { StageRunRequest::default() } else {
        serde_json::from_slice::<StageRunRequest>(&body).map_err(|error| ApiError::bad_request(format!("invalid JSON: {error}")))?
    };
    let job_id = request.job_id.as_deref().map(DiscoveryJobId::try_new).transpose()?;
    Ok(Json(queue_run(&state, Some(company), stage, request.limit, job_id)?))
}
#[derive(Deserialize, Default)]
struct ArchiveRequest { company: Option<String>, #[serde(alias = "days")] older_than_days: Option<i64> }
async fn archive_jobs(State(state): State<SharedState>, Json(request): Json<ArchiveRequest>) -> Result<Json<PipelineRunStatus>, ApiError> {
    let company = request.company.as_deref().filter(|value| !value.is_empty()).map(DiscoveryCompany::from_str).transpose()?;
    let older_than_days = request.older_than_days.unwrap_or(30);
    if older_than_days < 0 { return Err(ApiError::bad_request("older-than-days must be non-negative")); }
    let scope = company.map(|value| format!(" for {}", value.slug())).unwrap_or_default();
    begin_run(&state, company, "archive", format!("Queued archive{scope} for jobs older than {older_than_days} days."), None, None)?;
    state.active_events.fetch_add(1, Ordering::SeqCst);
    if let Err(error) = state.archive_tx.send(ArchiveEvent { company, older_than_days }) {
        state.active_events.fetch_sub(1, Ordering::SeqCst);
        return Err(ApiError::bad_request(error.to_string()));
    }
    Ok(Json(state.pipeline_run.lock().unwrap().clone()))
}
fn pipeline_log_sink(state: SharedState) -> Arc<dyn Fn(String) + Send + Sync> {
    Arc::new(move |message: String| {
        if let Ok(mut pipeline_run) = state.pipeline_run.lock() {
            let stage = [("Listing jobs", "list-jobs"), ("Fetching ", "fetch-job-pages"), ("Parsing ", "parse-jobs"), ("Scoring ", "score-jobs")].into_iter().find_map(|(prefix, stage)| message.starts_with(prefix).then_some(stage));
            if let Some(stage) = stage { pipeline_run.stage = stage.to_string(); }
            if ["Fetched ", "Parsed ", "Scored "].iter().any(|prefix| message.starts_with(prefix)) { pipeline_run.processed += 1; }
            if ["Fetch failed ", "Parse failed ", "Scoring failed ", "Scoring rejected ", "Cannot read raw "].iter().any(|prefix| message.starts_with(prefix)) { pipeline_run.failed += 1; }
            pipeline_run.logs.push(message);
            if pipeline_run.logs.len() > 500 { let excess = pipeline_run.logs.len() - 500; pipeline_run.logs.drain(0..excess); }
        }
    })
}
fn build_pipeline(state: &SharedState, config: DiscoveryConfig) -> Pipeline {
    let rater = match config.scoring.provider.to_ascii_lowercase().as_str() {
        "openrouter" => Some(Arc::new(jobdesk_job_pipeline::rating::OpenRouterJobScorer::new(config.scoring.clone())) as Arc<dyn jobdesk_job_pipeline::rating::JobScorer>),
        "deepseek" => Some(Arc::new(jobdesk_job_pipeline::rating::DeepSeekJobScorer::new(config.scoring.clone())) as Arc<dyn jobdesk_job_pipeline::rating::JobScorer>),
        _ => None,
    };
    Pipeline::new(state.discovery_store.clone(), state.companies.provider_registry(), config, rater).with_log_sink(pipeline_log_sink(state.clone()))
}
async fn run_stage_event(state: &SharedState, stage: Stage, event: &StageEvent) -> bool {
    let config = DiscoveryConfig::load_or_default("job-pipeline.toml").unwrap_or_default();
    let pipeline = build_pipeline(state, config);
    let options = RunOptions { stage, company: Some(event.company), limit: event.limit, job_id: event.job_id.clone() };
    match pipeline.run(&options).await {
        Ok(_) => true,
        Err(error) => { let mut pipeline_run = state.pipeline_run.lock().unwrap(); pipeline_run.message = Some(error.to_string()); pipeline_run.logs.push(format!("{stage} failed: {error}")); false }
    }
}
async fn stage_worker(state: SharedState, mut rx: mpsc::UnboundedReceiver<StageEvent>, stage: Stage) {
    while let Some(event) = rx.recv().await {
        let ok = run_stage_event(&state, stage, &event).await;
        if ok && event.chain {
            let next = match stage { Stage::ListJobs => Some(Stage::FetchJobPages), Stage::FetchJobPages => Some(Stage::ParseJobs), Stage::ParseJobs => Some(Stage::ScoreJobs), _ => None };
            if let Some(next) = next { let _ = send_stage_event(&state, next, event.company, true, event.limit, event.job_id.clone()); }
        }
        finish_event(&state);
    }
}
async fn archive_worker(state: SharedState, mut rx: mpsc::UnboundedReceiver<ArchiveEvent>) {
    while let Some(event) = rx.recv().await {
        let mut config = DiscoveryConfig::load_or_default("job-pipeline.toml").unwrap_or_default();
        config.archive.older_than_days = event.older_than_days;
        let pipeline = Pipeline::new(state.discovery_store.clone(), state.companies.provider_registry(), config, None);
        let result = pipeline.run(&RunOptions { stage: Stage::ArchiveOldJobs, company: event.company, limit: None, job_id: None }).await;
        {
            let mut pipeline_run = state.pipeline_run.lock().unwrap();
            match result {
                Ok(report) => { pipeline_run.processed = report.processed; pipeline_run.failed = report.failed; pipeline_run.logs.push(format!("Archived {} job(s).", report.processed)); }
                Err(error) => { pipeline_run.status = "failed".to_string(); pipeline_run.message = Some(error.to_string()); pipeline_run.logs.push(format!("Archive failed: {error}")); }
            }
        }
        finish_event(&state);
    }
}
async fn latest_pipeline_run(State(state): State<SharedState>) -> Json<Option<PipelineRunStatus>> {
    let pipeline_run = state.pipeline_run.lock().unwrap().clone();
    Json((pipeline_run.id != 0).then_some(pipeline_run))
}
#[derive(Deserialize)]
struct JobsQuery { company: Option<String> }
#[derive(Deserialize)]
struct PendingRequest { company: String, job_id: String }
#[derive(Deserialize)]
struct PendingStatusRequest { status: String }
async fn list_pending(State(state): State<SharedState>) -> Result<Json<Vec<jobdesk_job_pipeline::PendingApplication>>, ApiError> {
    Ok(Json(state.discovery_store.list_pending_applications()?))
}
async fn add_pending(State(state): State<SharedState>, Json(request): Json<PendingRequest>) -> Result<Json<jobdesk_job_pipeline::PendingApplication>, ApiError> {
    let company = DiscoveryCompany::from_str(&request.company)?;
    let job_id = DiscoveryJobId::try_new(request.job_id.clone())?;
    let stored = state.discovery_store.active_jobs(Some(company))?.into_iter().find(|job| job.job_id.as_str() == request.job_id).ok_or_else(|| ApiError::not_found("job not found"))?;
    let Some(scored) = stored.rated else { return Err(ApiError::bad_request("job is not scored yet")); };
    Ok(Json(state.discovery_store.add_pending_application(company, &job_id, &scored.job_url, &scored.title)?))
}
async fn set_pending_status(State(state): State<SharedState>, Path((company, job_id)): Path<(String, String)>, Json(request): Json<PendingStatusRequest>) -> Result<Json<jobdesk_job_pipeline::PendingApplication>, ApiError> {
    let company = DiscoveryCompany::from_str(&company)?;
    let job_id = DiscoveryJobId::try_new(job_id)?;
    let status = request.status.trim().to_ascii_lowercase();
    if !matches!(status.as_str(), "pending" | "in_progress" | "applied" | "failed" | "blocked") { return Err(ApiError::bad_request("status must be pending, in_progress, applied, failed, or blocked")); }
    Ok(Json(state.discovery_store.set_pending_status(company, &job_id, &status)?))
}
async fn list_jobs(State(state): State<SharedState>, Query(query): Query<JobsQuery>) -> Result<Json<serde_json::Value>, ApiError> {
    let company = query.company.as_deref().map(DiscoveryCompany::from_str).transpose()?;
    let pending: HashMap<(String, String), String> = state.discovery_store.list_pending_applications()?.into_iter().map(|item| ((item.company, item.job_id), item.status)).collect();
    let mut jobs = Vec::new();
    for stored in state.discovery_store.active_jobs(company)? {
        let Some(scored) = stored.rated else { continue; };
        let pending_status = pending.get(&(stored.company.slug().to_string(), stored.job_id.as_str().to_string())).cloned();
        jobs.push(serde_json::json!({
            "company": stored.company.slug(), "company_name": stored.company.display_name(), "job_id": stored.job_id.as_str(),
            "title": scored.title, "role": scored.role.to_string(), "level": scored.level, "country": scored.country,
            "rating": scored.score, "positives": scored.positives, "negatives": scored.negatives,
            "description": stored.description, "job_url": scored.job_url, "pending": pending_status,
        }));
    }
    jobs.sort_by(|a, b| b["rating"].as_u64().cmp(&a["rating"].as_u64()).then_with(|| a["company"].as_str().cmp(&b["company"].as_str())).then_with(|| a["title"].as_str().cmp(&b["title"].as_str())));
    Ok(Json(serde_json::json!({ "jobs": jobs })))
}
struct ApiError { status: StatusCode, message: String }
impl ApiError {
    fn new(status: StatusCode, message: impl Into<String>) -> Self { Self { status, message: message.into() } }
    fn conflict(message: impl Into<String>) -> Self { Self::new(StatusCode::CONFLICT, message) }
    fn not_found(message: impl Into<String>) -> Self { Self::new(StatusCode::NOT_FOUND, message) }
    fn bad_request(message: impl Into<String>) -> Self { Self::new(StatusCode::BAD_REQUEST, message) }
}
impl IntoResponse for ApiError {
    fn into_response(self) -> Response { (self.status, Json(serde_json::json!({ "ok": false, "error": self.message }))).into_response() }
}
impl From<jobdesk_job_pipeline::Error> for ApiError {
    fn from(value: jobdesk_job_pipeline::Error) -> Self {
        let status = match value {
            jobdesk_job_pipeline::Error::UnsupportedCompany(_) | jobdesk_job_pipeline::Error::InvalidJobId(_) | jobdesk_job_pipeline::Error::Config(_) => StatusCode::BAD_REQUEST,
            jobdesk_job_pipeline::Error::JobNotFound { .. } => StatusCode::NOT_FOUND,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        Self::new(status, value.to_string())
    }
}
fn env_or(name: &str, default: &str) -> String { std::env::var(name).unwrap_or_else(|_| default.to_string()) }
