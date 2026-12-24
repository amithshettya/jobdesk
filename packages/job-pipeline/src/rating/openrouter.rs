use crate::config::ScoringConfig;
use crate::model::Rating;
use crate::rating::chat::{request_body, request_score};
use crate::rating::{JobScorer, RatingInput};
use crate::Result;
use async_trait::async_trait;
pub struct OpenRouterJobScorer { config: ScoringConfig }
impl OpenRouterJobScorer { pub fn new(config: ScoringConfig) -> Self { Self { config } } }
#[async_trait]
impl JobScorer for OpenRouterJobScorer {
    async fn rate(&self, input: &RatingInput) -> Result<Rating> {
        let body = request_body(&self.config, input);
        request_score(&self.config, "OpenRouter", body).await
    }
}
