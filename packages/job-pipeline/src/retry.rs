use crate::Result;
use std::future::Future;
use std::time::Duration;
#[derive(Debug, Clone)]
pub struct RetryPolicy { pub max_attempts: u32, pub initial_delay: Duration, pub max_delay: Duration, pub multiplier: f64 }
impl Default for RetryPolicy {
    fn default() -> Self { Self { max_attempts: 5, initial_delay: Duration::from_millis(500), max_delay: Duration::from_secs(30), multiplier: 2.0 } }
}
impl RetryPolicy {
    pub async fn run<F, Fut, T>(&self, mut operation: F) -> Result<T>
    where F: FnMut(u32) -> Fut, Fut: Future<Output = Result<T>> {
        let attempts = self.max_attempts.max(1);
        let mut delay = self.initial_delay;
        let mut last_error = None;
        for attempt in 1..=attempts {
            match operation(attempt).await {
                Ok(value) => return Ok(value),
                Err(error) => { tracing::warn!(attempt, max_attempts = attempts, %error, "operation failed, retrying"); last_error = Some(error); }
            }
            if attempt < attempts {
                tokio::time::sleep(delay).await;
                delay = Duration::from_secs_f64((delay.as_secs_f64() * self.multiplier).min(self.max_delay.as_secs_f64()));
            }
        }
        Err(last_error.expect("at least one attempt is always made"))
    }
}
