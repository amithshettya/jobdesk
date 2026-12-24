use crate::config::ScoringConfig;
use crate::model::Rating;
use crate::rating::chat::{request_body, request_score};
use crate::rating::{JobScorer, RatingInput};
use crate::Result;
use async_trait::async_trait;
pub struct DeepSeekJobScorer { config: ScoringConfig }
impl DeepSeekJobScorer { pub fn new(config: ScoringConfig) -> Self { Self { config } } }
#[async_trait]
impl JobScorer for DeepSeekJobScorer {
    async fn rate(&self, input: &RatingInput) -> Result<Rating> {
        let mut body = request_body(&self.config, input);
        body["thinking"] = serde_json::json!({"type": "disabled"});
        request_score(&self.config, "DeepSeek", body).await
    }
}
