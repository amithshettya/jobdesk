mod chat;
mod deepseek;
mod openrouter;
mod prompt;
use crate::model::{CandidateProfile, Company, ParsedJob, Rating};
use crate::Result;
use async_trait::async_trait;
pub use deepseek::DeepSeekJobScorer;
pub use openrouter::OpenRouterJobScorer;
pub use prompt::build_prompt;
pub const SCORING_TOOL_NAME: &str = "submit_job_score";
#[derive(Debug, Clone)]
pub struct RatingInput { pub company: Company, pub job: ParsedJob, pub profile: CandidateProfile }
#[async_trait]
pub trait JobScorer: Send + Sync { async fn rate(&self, input: &RatingInput) -> Result<Rating>; }
pub fn scoring_output_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "object", "additionalProperties": false,
        "properties": {
            "positives": { "type": "array", "description": "Concrete reasons this job matches the user.", "items": { "type": "string" }, "minItems": 1 },
            "negatives": { "type": "array", "description": "Concrete reasons this job does not match the user.", "items": { "type": "string" }, "minItems": 1 },
            "score": { "type": "integer", "description": "Overall fit from 0 to 100.", "minimum": 0, "maximum": 100 }
        },
        "required": ["positives", "negatives", "score"]
    })
}
