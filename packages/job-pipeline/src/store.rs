use crate::model::{Company, JobId, JobListing, ParsedJob, RawJob, Role, ScoredJob};
use crate::{Error, Result};
use chrono::{DateTime, Utc};
use rusqlite::types::Value;
use rusqlite::{params, params_from_iter, Connection, Row};
use std::path::Path;
use std::str::FromStr;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;
const SCHEMA: &str = "PRAGMA journal_mode = WAL;
CREATE TABLE IF NOT EXISTS jobs (company TEXT NOT NULL, job_id TEXT NOT NULL, listing_url TEXT NOT NULL, title TEXT, listed_at TEXT NOT NULL, fetched_at TEXT, raw_body TEXT, raw_content_type TEXT, raw_fetched_at TEXT, parsed_at TEXT, description TEXT, product TEXT, role TEXT, level TEXT, min_experience_years INTEGER, domain TEXT, country TEXT, job_url TEXT, rated_at TEXT, score INTEGER, positives_json TEXT, negatives_json TEXT, archived_at TEXT, PRIMARY KEY (company, job_id));
CREATE INDEX IF NOT EXISTS idx_jobs_stage ON jobs (company, fetched_at, parsed_at, rated_at, archived_at);
CREATE TABLE IF NOT EXISTS pending_applications (company TEXT NOT NULL, job_id TEXT NOT NULL, job_url TEXT NOT NULL, title TEXT NOT NULL, status TEXT NOT NULL DEFAULT 'pending', created_at TEXT NOT NULL, updated_at TEXT NOT NULL, PRIMARY KEY (company, job_id));";
const PENDING_COLUMNS: &str = "company, job_id, job_url, title, status, created_at, updated_at";
#[derive(Clone)]
pub struct Store { conn: Arc<Mutex<Connection>> }
impl Store {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        if let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) { std::fs::create_dir_all(parent).map_err(|source| Error::io(parent, source))?; }
        let conn = Connection::open(path)?;
        conn.busy_timeout(Duration::from_secs(10))?;
        migrate_legacy_tables(&conn)?;
        conn.execute_batch(SCHEMA)?;
        Ok(Self { conn: Arc::new(Mutex::new(conn)) })
    }
    pub(crate) fn connection(&self) -> Result<MutexGuard<'_, Connection>> {
        self.conn.lock().map_err(|_| Error::Database("store connection lock poisoned".to_string()))
    }
    pub fn insert_listing(&self, company: Company, job_id: &JobId, listing_url: &str, at: DateTime<Utc>) -> Result<bool> {
        let conn = self.connection()?;
        let changed = conn.execute("INSERT OR IGNORE INTO jobs (company, job_id, listing_url, listed_at) VALUES (?1, ?2, ?3, ?4)", params![company.slug(), job_id.as_str(), listing_url, at.to_rfc3339()])?;
        Ok(changed > 0)
    }
    pub fn write_raw(&self, company: Company, job_id: &JobId, raw: &RawJob, fetched_at: DateTime<Utc>) -> Result<()> {
        let conn = self.connection()?;
        let changed = conn.execute("UPDATE jobs SET raw_body = ?3, raw_content_type = ?4, raw_fetched_at = ?5, fetched_at = ?6 WHERE company = ?1 AND job_id = ?2", params![company.slug(), job_id.as_str(), raw.body, raw.content_type, raw.fetched_at.to_rfc3339(), fetched_at.to_rfc3339()])?;
        ensure_updated(changed, company, job_id)
    }
    pub fn read_raw(&self, company: Company, job_id: &JobId) -> Result<RawJob> {
        let conn = self.connection()?;
        let mut stmt = conn.prepare("SELECT raw_body, raw_content_type, raw_fetched_at FROM jobs WHERE company = ?1 AND job_id = ?2")?;
        let mut rows = stmt.query(params![company.slug(), job_id.as_str()])?;
        let Some(row) = rows.next()? else { return Err(not_found(company, job_id)); };
        let Some(body) = row.get::<_, Option<String>>(0)? else { return Err(not_found(company, job_id)); };
        let fetched_at = match row.get::<_, Option<String>>(2)? { Some(value) => parse_time(&value)?, None => Utc::now() };
        Ok(RawJob { body, content_type: row.get(1)?, fetched_at })
    }
    pub fn write_parsed(&self, company: Company, job_id: &JobId, parsed: &ParsedJob, parsed_at: DateTime<Utc>) -> Result<()> {
        let conn = self.connection()?;
        let changed = conn.execute("UPDATE jobs SET title = ?3, description = ?4, product = ?5, role = ?6, level = ?7, min_experience_years = ?8, domain = ?9, country = ?10, job_url = ?11, parsed_at = ?12 WHERE company = ?1 AND job_id = ?2", params![company.slug(), job_id.as_str(), parsed.title, parsed.description, parsed.product, parsed.role.as_str(), parsed.level, parsed.min_experience_years.map(i64::from), parsed.domain, parsed.country, parsed.job_url, parsed_at.to_rfc3339()])?;
        ensure_updated(changed, company, job_id)
    }
    pub fn add_pending_application(&self, company: Company, job_id: &JobId, job_url: &str, title: &str) -> Result<PendingApplication> {
        let now = Utc::now().to_rfc3339();
        {
            let conn = self.connection()?;
            conn.execute("INSERT INTO pending_applications (company, job_id, job_url, title, status, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, 'pending', ?5, ?5) ON CONFLICT(company, job_id) DO UPDATE SET job_url = excluded.job_url, title = excluded.title, status = 'pending', updated_at = excluded.updated_at", params![company.slug(), job_id.as_str(), job_url, title, now])?;
        }
        self.pending_application(company, job_id)?.ok_or_else(|| not_found(company, job_id))
    }
    pub fn pending_application(&self, company: Company, job_id: &JobId) -> Result<Option<PendingApplication>> {
        let conn = self.connection()?;
        query_pending(&conn, company, job_id)
    }
    pub fn list_pending_applications(&self) -> Result<Vec<PendingApplication>> {
        let conn = self.connection()?;
        let mut stmt = conn.prepare(&format!("SELECT {PENDING_COLUMNS} FROM pending_applications ORDER BY created_at ASC, company ASC, job_id ASC"))?;
        let rows = stmt.query_map([], row_to_pending_application)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }
    pub fn set_pending_status(&self, company: Company, job_id: &JobId, status: &str) -> Result<PendingApplication> {
        let now = Utc::now().to_rfc3339();
        {
            let conn = self.connection()?;
            let changed = conn.execute("UPDATE pending_applications SET status = ?3, updated_at = ?4 WHERE company = ?1 AND job_id = ?2", params![company.slug(), job_id.as_str(), status, now])?;
            if changed == 0 { return Err(not_found(company, job_id)); }
        }
        self.pending_application(company, job_id)?.ok_or_else(|| not_found(company, job_id))
    }
    pub fn pending_fetch(&self, company: Company, limit: Option<usize>) -> Result<Vec<JobListing>> { self.pending_listings(company, limit, "fetch") }
    pub fn pending_parse(&self, company: Company, limit: Option<usize>) -> Result<Vec<JobListing>> { self.pending_listings(company, limit, "parse") }
    pub fn pending_score(&self, company: Company, limit: Option<usize>) -> Result<Vec<JobListing>> { self.pending_listings(company, limit, "score") }
    fn pending_listings(&self, company: Company, limit: Option<usize>, stage: &str) -> Result<Vec<JobListing>> {
        let filter = stage_filter(stage)?;
        let conn = self.connection()?;
        let mut stmt = conn.prepare(&format!("SELECT job_id, listing_url, title FROM jobs WHERE company = ?1 AND archived_at IS NULL AND {filter} ORDER BY rowid LIMIT ?2"))?;
        let rows = stmt.query_map(params![company.slug(), limit_value(limit)], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, Option<String>>(2)?)))?;
        let mut listings = Vec::new();
        for row in rows {
            let (id, listing_url, title) = row?;
            listings.push(JobListing { company, id: JobId::try_new(id)?, listing_url, title });
        }
        Ok(listings)
    }
    pub fn pending_single(&self, company: Company, job_id: &JobId, stage: &str) -> Result<Option<JobListing>> {
        let filter = stage_filter(stage)?;
        let conn = self.connection()?;
        let mut stmt = conn.prepare(&format!("SELECT job_id, listing_url, title FROM jobs WHERE company = ?1 AND job_id = ?2 AND archived_at IS NULL AND {filter}"))?;
        let mut rows = stmt.query(params![company.slug(), job_id.as_str()])?;
        if let Some(row) = rows.next()? {
            return Ok(Some(JobListing { company, id: JobId::try_new(row.get::<_, String>(0)?)?, listing_url: row.get(1)?, title: row.get(2)? }));
        }
        drop(rows);
        drop(stmt);
        let exists: i64 = conn.query_row("SELECT COUNT(*) FROM jobs WHERE company = ?1 AND job_id = ?2", params![company.slug(), job_id.as_str()], |row| row.get(0))?;
        if exists > 0 { Err(Error::Config(format!("job {}/{} is not pending for stage {stage}", company.slug(), job_id.as_str()))) }
        else { Err(not_found(company, job_id)) }
    }
    pub fn read_parsed_job(&self, company: Company, job_id: &JobId) -> Result<Option<ParsedJob>> {
        let conn = self.connection()?;
        let mut stmt = conn.prepare("SELECT title, description, product, role, level, min_experience_years, domain, country, job_url FROM jobs WHERE company = ?1 AND job_id = ?2")?;
        let mut rows = stmt.query(params![company.slug(), job_id.as_str()])?;
        let Some(row) = rows.next()? else { return Ok(None); };
        let (title, role, job_url): (Option<String>, Option<String>, Option<String>) = (row.get(0)?, row.get(3)?, row.get(8)?);
        let (Some(title), Some(role), Some(job_url)) = (title, role, job_url) else { return Ok(None); };
        Ok(Some(ParsedJob { title, description: row.get::<_, Option<String>>(1)?.unwrap_or_default(), product: row.get(2)?, role: Role::from_str(&role)?, level: row.get(4)?, min_experience_years: experience(row.get(5)?)?, domain: row.get(6)?, country: row.get(7)?, job_url }))
    }
    pub fn write_rating(&self, company: Company, job_id: &JobId, rated: &ScoredJob) -> Result<()> {
        let (positives, negatives) = (serde_json::to_string(&rated.positives)?, serde_json::to_string(&rated.negatives)?);
        let conn = self.connection()?;
        let changed = conn.execute("UPDATE jobs SET title = ?3, product = ?4, role = ?5, level = ?6, min_experience_years = ?7, domain = ?8, country = ?9, job_url = ?10, rated_at = ?11, score = ?12, positives_json = ?13, negatives_json = ?14 WHERE company = ?1 AND job_id = ?2", params![company.slug(), job_id.as_str(), rated.title, rated.product, rated.role.as_str(), rated.level, rated.min_experience_years.map(i64::from), rated.domain, rated.country, rated.job_url, rated.rated_at.to_rfc3339(), i64::from(rated.score), positives, negatives])?;
        ensure_updated(changed, company, job_id)
    }
    pub fn company_counts(&self) -> Result<Vec<CompanyCounts>> {
        let conn = self.connection()?;
        let mut stmt = conn.prepare("SELECT company, COUNT(*), SUM(CASE WHEN rated_at IS NOT NULL THEN 1 ELSE 0 END) FROM jobs WHERE archived_at IS NULL GROUP BY company")?;
        let rows = stmt.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?, row.get::<_, Option<i64>>(2)?)))?;
        let mut counts = Vec::new();
        for row in rows {
            let (company, active, rated) = row?;
            counts.push(CompanyCounts { company: Company::from_str(&company)?, active, rated: rated.unwrap_or(0) });
        }
        Ok(counts)
    }
    pub fn active_jobs(&self, company: Option<Company>) -> Result<Vec<StoredJob>> {
        let conn = self.connection()?;
        let mut sql = String::from("SELECT company, job_id, description, title, product, role, level, min_experience_years, domain, country, job_url, rated_at, positives_json, negatives_json, score FROM jobs WHERE archived_at IS NULL");
        let mut values: Vec<Value> = Vec::new();
        if let Some(company) = company { sql.push_str(" AND company = ?1"); values.push(Value::Text(company.slug().to_string())); }
        sql.push_str(" ORDER BY company ASC, job_id ASC");
        let mut stmt = conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(values.iter()), |row| Ok(row_to_stored_job(row)))?;
        let mut jobs = Vec::new();
        for row in rows { jobs.push(row??); }
        Ok(jobs)
    }
    pub fn archive_job(&self, company: Company, job_id: &JobId, at: DateTime<Utc>) -> Result<()> {
        let conn = self.connection()?;
        let changed = conn.execute("UPDATE jobs SET archived_at = ?3 WHERE company = ?1 AND job_id = ?2 AND archived_at IS NULL", params![company.slug(), job_id.as_str(), at.to_rfc3339()])?;
        ensure_updated(changed, company, job_id)
    }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompanyCounts { pub company: Company, pub active: i64, pub rated: i64 }
#[derive(Debug, Clone)]
pub struct StoredJob { pub company: Company, pub job_id: JobId, pub description: String, pub rated: Option<ScoredJob> }
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PendingApplication { pub company: String, pub job_id: String, pub job_url: String, pub title: String, pub status: String, pub created_at: String, pub updated_at: String }
fn stage_filter(stage: &str) -> Result<&'static str> {
    match stage {
        "fetch" => Ok("fetched_at IS NULL AND listing_url <> ''"),
        "parse" => Ok("fetched_at IS NOT NULL AND parsed_at IS NULL"),
        "score" => Ok("parsed_at IS NOT NULL AND rated_at IS NULL"),
        _ => Err(Error::Config(format!("unknown single-job stage: {stage}"))),
    }
}
fn query_pending(conn: &Connection, company: Company, job_id: &JobId) -> Result<Option<PendingApplication>> {
    let mut stmt = conn.prepare(&format!("SELECT {PENDING_COLUMNS} FROM pending_applications WHERE company = ?1 AND job_id = ?2"))?;
    let mut rows = stmt.query(params![company.slug(), job_id.as_str()])?;
    let Some(row) = rows.next()? else { return Ok(None); };
    Ok(Some(row_to_pending_application(row)?))
}
fn row_to_pending_application(row: &Row<'_>) -> rusqlite::Result<PendingApplication> {
    Ok(PendingApplication { company: row.get(0)?, job_id: row.get(1)?, job_url: row.get(2)?, title: row.get(3)?, status: row.get(4)?, created_at: row.get(5)?, updated_at: row.get(6)? })
}
fn row_to_stored_job(row: &Row<'_>) -> Result<StoredJob> {
    let company = Company::from_str(&row.get::<_, String>(0)?)?;
    let job_id = JobId::try_new(row.get::<_, String>(1)?)?;
    let description = row.get::<_, Option<String>>(2)?.unwrap_or_default();
    let rated = match (row.get::<_, Option<String>>(3)?, row.get::<_, Option<String>>(5)?, row.get::<_, Option<String>>(10)?, row.get::<_, Option<String>>(11)?, row.get::<_, Option<String>>(12)?, row.get::<_, Option<String>>(13)?, row.get::<_, Option<i64>>(14)?) {
        (Some(title), Some(role), Some(job_url), Some(rated_at), Some(positives), Some(negatives), Some(score)) => Some(ScoredJob {
            title, product: row.get(4)?, role: Role::from_str(&role)?, level: row.get(6)?, min_experience_years: experience(row.get(7)?)?, domain: row.get(8)?, country: row.get(9)?, job_url,
            rated_at: parse_time(&rated_at)?, positives: serde_json::from_str(&positives)?, negatives: serde_json::from_str(&negatives)?, score: u8::try_from(score).map_err(|_| Error::Database(format!("invalid score: {score}")))?,
        }),
        _ => None,
    };
    Ok(StoredJob { company, job_id, description, rated })
}
fn experience(value: Option<i64>) -> Result<Option<u32>> {
    value.map(|value| u32::try_from(value).map_err(|_| Error::Database(format!("invalid experience years: {value}")))).transpose()
}
fn table_exists(conn: &Connection, name: &str) -> Result<bool> {
    Ok(conn.query_row("SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)", params![name], |row| row.get(0))?)
}
fn table_columns(conn: &Connection, table: &str) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(&format!("PRAGMA table_info({table})"))?;
    let mut rows = stmt.query([])?;
    let mut columns = Vec::new();
    while let Some(row) = rows.next()? { columns.push(row.get::<_, String>(1)?); }
    Ok(columns)
}
fn migrate_legacy_tables(conn: &Connection) -> Result<()> {
    let current_jobs = table_exists(conn, "jobs")? && table_columns(conn, "jobs")?.iter().any(|name| name == "listed_at");
    if table_exists(conn, "jobs")? && !current_jobs { let legacy_name = unique_legacy_name(conn, "legacy_jobs")?; conn.execute_batch(&format!("ALTER TABLE jobs RENAME TO {legacy_name};"))?; }
    for (from, to) in [("scout_jobs", "jobs"), ("distill_jobs", "jobs")] {
        if !table_exists(conn, to)? && table_exists(conn, from)? { conn.execute_batch(&format!("ALTER TABLE {from} RENAME TO {to};"))?; }
    }
    if table_exists(conn, "jobs")? {
        let columns = table_columns(conn, "jobs")?;
        for (from, to) in [("url", "listing_url"), ("scraped_at", "fetched_at"), ("rating", "score")] {
            if columns.iter().any(|name| name == from) && !columns.iter().any(|name| name == to) { conn.execute_batch(&format!("ALTER TABLE jobs RENAME COLUMN {from} TO {to};"))?; }
        }
    }
    conn.execute_batch("DROP INDEX IF EXISTS idx_distill_jobs_stage; DROP INDEX IF EXISTS idx_scout_jobs_stage;")?;
    Ok(())
}
fn unique_legacy_name(conn: &Connection, base: &str) -> Result<String> {
    if !table_exists(conn, base)? { return Ok(base.to_string()); }
    let mut index = 1usize;
    loop {
        let candidate = format!("{base}_{index}");
        if !table_exists(conn, &candidate)? { return Ok(candidate); }
        index += 1;
    }
}
fn limit_value(limit: Option<usize>) -> i64 { limit.map(|value| value as i64).unwrap_or(-1) }
fn parse_time(value: &str) -> Result<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value).map(|value| value.with_timezone(&Utc)).map_err(|error| Error::Database(format!("invalid timestamp '{value}': {error}")))
}
fn ensure_updated(changed: usize, company: Company, job_id: &JobId) -> Result<()> {
    if changed == 0 { Err(not_found(company, job_id)) } else { Ok(()) }
}
fn not_found(company: Company, job_id: &JobId) -> Error {
    Error::JobNotFound { company: company.slug().to_string(), job_id: job_id.to_string() }
}
