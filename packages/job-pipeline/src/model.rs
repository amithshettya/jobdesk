use crate::{Error, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fmt;
use std::str::FromStr;
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Company { Google, Meta, Amazon, Apple, Netflix, Reddit, OpenAI, Anthropic, Datadog, Databricks, EpicGames }
impl Company {
    pub const ALL: [Company; 11] = [Company::Google, Company::Meta, Company::Amazon, Company::Apple, Company::Netflix, Company::Reddit, Company::OpenAI, Company::Anthropic, Company::Datadog, Company::Databricks, Company::EpicGames];
    pub const fn slug(self) -> &'static str {
        match self { Company::Google => "google", Company::Meta => "meta", Company::Amazon => "amazon", Company::Apple => "apple", Company::Netflix => "netflix", Company::Reddit => "reddit", Company::OpenAI => "openai", Company::Anthropic => "anthropic", Company::Datadog => "datadog", Company::Databricks => "databricks", Company::EpicGames => "epicgames" }
    }
    pub const fn display_name(self) -> &'static str {
        match self { Company::Google => "Google", Company::Meta => "Meta", Company::Amazon => "Amazon", Company::Apple => "Apple", Company::Netflix => "Netflix", Company::Reddit => "Reddit", Company::OpenAI => "OpenAI", Company::Anthropic => "Anthropic", Company::Datadog => "Datadog", Company::Databricks => "Databricks", Company::EpicGames => "Epic Games" }
    }
}
impl fmt::Display for Company {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(self.display_name()) }
}
impl FromStr for Company {
    type Err = Error;
    fn from_str(value: &str) -> Result<Self> {
        let normalized = value.trim().to_ascii_lowercase();
        Company::ALL.into_iter().find(|company| company.slug() == normalized).ok_or(Error::UnsupportedCompany(normalized))
    }
}
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct JobId(String);
impl JobId {
    pub fn try_new(value: impl Into<String>) -> Result<Self> {
        let value = value.into();
        let valid = !value.is_empty() && value != "." && value != ".." && !value.contains(['/', '\\', '\0', '\n', '\r', '\t']);
        if valid { Ok(Self(value)) } else { Err(Error::InvalidJobId(value)) }
    }
    pub fn as_str(&self) -> &str { &self.0 }
}
impl fmt::Display for JobId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(&self.0) }
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobListing { pub company: Company, pub id: JobId, pub listing_url: String, pub title: Option<String> }
#[derive(Debug, Clone)]
pub struct RawJob { pub body: String, pub content_type: Option<String>, pub fetched_at: DateTime<Utc> }
impl RawJob {
    pub fn text(body: String, content_type: &str) -> Self { Self { body, content_type: Some(content_type.to_string()), fetched_at: Utc::now() } }
}
#[derive(Debug, Clone)]
pub struct ParsedJob {
    pub title: String,
    pub description: String,
    pub product: Option<String>,
    pub role: Role,
    pub level: Option<String>,
    pub min_experience_years: Option<u32>,
    pub domain: Option<String>,
    pub country: Option<String>,
    pub job_url: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    #[serde(rename = "software engineer")] SoftwareEngineer,
    #[serde(rename = "manager")] Manager,
    #[serde(rename = "data scientist")] DataScientist,
    #[serde(rename = "other")] Other,
}
impl Role {
    pub const fn as_str(self) -> &'static str {
        match self { Role::SoftwareEngineer => "software engineer", Role::Manager => "manager", Role::DataScientist => "data scientist", Role::Other => "other" }
    }
    pub fn normalize_title(title: &str) -> Self {
        let title = title.to_ascii_lowercase();
        if title.contains("data scientist") || title.contains("data science") { Self::DataScientist }
        else if title.contains("manager") || title.contains("director") || title.contains("head of") || title.contains("vice president") || title.contains("chief ") { Self::Manager }
        else if is_relevant_title(&title) { Self::SoftwareEngineer } else { Self::Other }
    }
}
const ENGINEERING_KEYWORDS: &str = "engineer|engineering|software|developer|development|sde|swe|infrastructure|platform|backend|back end|back-end|systems|system|machine learning|ml|ai|artificial intelligence|performance|distributed|network|networking|cloud|full stack|fullstack|full-stack|frontend|front end|front-end|embedded|site reliability|sre|technical staff|architect|computer vision|robotics|compiler|kernel|gpu|storage|database|security";
const EXCLUDED_ROLE_KEYWORDS: &str = "sales|account executive|account manager|customer success|customer support|recruiter|recruiting|talent|marketing|legal|counsel|finance|accounting|support|business development|partnership|partnerships|program manager|program management|technical program|product manager|project manager|project management|manager|director|head of|vice president|chief|president|human resources|people partner|communications|policy|designer|design verification|ux|ui|brand|writer|editor|business operations|sales operations|people operations|talent operations|revenue operations|recruiting operations|administrative|assistant|coordinator|analyst|consultant";
const EXCLUDED_DEPARTMENT_KEYWORDS: &str = "sales|marketing|legal|finance|accounting|recruiting|talent|human resources|customer success|customer support|support|business development|partnership|partnerships|program management|project management|product management|technical program|communications|policy|business operations|sales operations|people operations|revenue operations|administrative|design";
fn contains_keyword(haystack: &str, keyword: &str) -> bool {
    if keyword.contains(' ') || keyword.contains('-') { haystack.contains(keyword) }
    else { haystack.split(|character: char| !character.is_ascii_alphanumeric()).any(|token| token == keyword) }
}
fn contains_any(haystack: &str, keywords: &str) -> bool { keywords.split('|').any(|keyword| contains_keyword(haystack, keyword)) }
fn title_looks_engineering(title: &str) -> bool {
    let lower = title.to_ascii_lowercase();
    !contains_any(&lower, EXCLUDED_ROLE_KEYWORDS) && contains_any(&lower, ENGINEERING_KEYWORDS)
}
pub fn is_relevant_title(title: &str) -> bool { title_looks_engineering(title) }
pub fn is_relevant_job(title: &str, department: Option<&str>) -> bool {
    if !title_looks_engineering(title) { return false; }
    if let Some(department) = department {
        let lower = department.to_ascii_lowercase();
        if contains_any(&lower, EXCLUDED_DEPARTMENT_KEYWORDS) { return false; }
    }
    true
}
impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { f.write_str(self.as_str()) }
}
impl FromStr for Role {
    type Err = Error;
    fn from_str(value: &str) -> Result<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "software engineer" => Ok(Role::SoftwareEngineer),
            "manager" => Ok(Role::Manager),
            "data scientist" => Ok(Role::DataScientist),
            "other" => Ok(Role::Other),
            other => Err(Error::Config(format!("unknown role: {other}"))),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rating { pub positives: Vec<String>, pub negatives: Vec<String>, pub score: u8 }
impl Rating {
    pub fn validate(&self) -> Result<()> {
        if self.score > 100 { Err(Error::InvalidScore(u16::from(self.score))) }
        else if self.positives.is_empty() { Err(Error::Config("the scoring response must contain at least one positive".to_string())) }
        else if self.negatives.is_empty() { Err(Error::Config("the scoring response must contain at least one negative".to_string())) }
        else { Ok(()) }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ScoredJob {
    #[serde(rename = "Title")] pub title: String,
    #[serde(rename = "Product", skip_serializing_if = "Option::is_none")] pub product: Option<String>,
    #[serde(rename = "Role")] pub role: Role,
    #[serde(rename = "Level", skip_serializing_if = "Option::is_none")] pub level: Option<String>,
    #[serde(rename = "Min experience", skip_serializing_if = "Option::is_none")] pub min_experience_years: Option<u32>,
    #[serde(rename = "Domain", skip_serializing_if = "Option::is_none")] pub domain: Option<String>,
    #[serde(rename = "Country", skip_serializing_if = "Option::is_none")] pub country: Option<String>,
    #[serde(rename = "Job URL")] pub job_url: String,
    #[serde(rename = "Rated at")] pub rated_at: DateTime<Utc>,
    #[serde(rename = "Positives")] pub positives: Vec<String>,
    #[serde(rename = "Negatives")] pub negatives: Vec<String>,
    #[serde(rename = "Score")] pub score: u8,
}
impl ScoredJob {
    pub fn from_parsed(parsed: ParsedJob, rating: Rating, rated_at: DateTime<Utc>) -> Self {
        Self { title: parsed.title, product: parsed.product, role: parsed.role, level: parsed.level, min_experience_years: parsed.min_experience_years, domain: parsed.domain, country: parsed.country, job_url: parsed.job_url, rated_at, positives: rating.positives, negatives: rating.negatives, score: rating.score }
    }
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CandidateProfile {
    #[serde(default)] pub experience: String,
    #[serde(default)] pub skills: String,
    #[serde(default)] pub preferences: String,
    #[serde(default, alias = "match_ideas")] pub match_guidance: String,
}
