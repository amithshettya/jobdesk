use crate::config::ScoringConfig;
use crate::model::Rating;
use crate::rating::{build_prompt, scoring_output_schema, RatingInput, SCORING_TOOL_NAME};
use crate::{Error, Result};
use serde::Deserialize;
const SYSTEM_PROMPT: &str = "You are a job-fit evaluator. Call submit_job_score exactly once. Use concrete evidence from the job description. Provide at least one positive and one negative, and an integer score from 0 to 100. Do not write prose outside the tool call.";
pub(super) fn request_body(config: &ScoringConfig, input: &RatingInput) -> serde_json::Value {
    serde_json::json!({
        "model": config.model,
        "messages": [{"role": "system", "content": SYSTEM_PROMPT}, {"role": "user", "content": build_prompt(input)}],
        "tools": [{"type": "function", "function": {"name": SCORING_TOOL_NAME, "description": "Submit the structured job score.", "parameters": scoring_output_schema()}}],
        "tool_choice": {"type": "function", "function": {"name": SCORING_TOOL_NAME}},
        "parallel_tool_calls": false, "temperature": 0.0, "max_tokens": config.max_tokens
    })
}
pub(super) async fn request_score(config: &ScoringConfig, provider: &str, body: serde_json::Value) -> Result<Rating> {
    let api_key = std::env::var(&config.api_key_env).map_err(|_| Error::Config(format!("{} is not set; copy .env or export the key", config.api_key_env)))?;
    let url = format!("{}/chat/completions", config.base_url.trim_end_matches('/'));
    let response = crate::http::client().post(url).bearer_auth(api_key).json(&body).send().await?;
    let status = response.status();
    let text = response.text().await?;
    if !status.is_success() { return Err(Error::Api(format!("{provider} returned {status}: {}", truncate(&text, 800)))); }
    let chat: ChatResponse = serde_json::from_str(&text)?;
    if let Some(error) = chat.error { return Err(Error::Api(format!("{provider} returned an error: {}", truncate(&error.to_string(), 800)))); }
    let message = chat.choices.into_iter().next().map(|choice| choice.message).ok_or_else(|| Error::Api(format!("{provider} returned no choices")))?;
    let call = message.tool_calls.and_then(|calls| calls.into_iter().find(|call| call.function.name == SCORING_TOOL_NAME)).ok_or_else(|| Error::Api(format!("{provider} did not call {SCORING_TOOL_NAME}; content was: {}", truncate(message.content.as_deref().unwrap_or(""), 500))))?;
    let rating: Rating = serde_json::from_str(&call.function.arguments)?;
    rating.validate()?;
    Ok(rating)
}
#[derive(Debug, Deserialize)]
struct ChatResponse { #[serde(default)] choices: Vec<Choice>, #[serde(default)] error: Option<serde_json::Value> }
#[derive(Debug, Deserialize)]
struct Choice { message: ChatMessage }
#[derive(Debug, Deserialize)]
struct ChatMessage { #[serde(default)] content: Option<String>, #[serde(default)] tool_calls: Option<Vec<ToolCall>> }
#[derive(Debug, Deserialize)]
struct ToolCall { function: FunctionCall }
#[derive(Debug, Deserialize)]
struct FunctionCall { name: String, arguments: String }
fn truncate(value: &str, limit: usize) -> String {
    if value.len() <= limit { return value.to_string(); }
    let mut end = limit;
    while !value.is_char_boundary(end) { end -= 1; }
    format!("{}…", &value[..end])
}
