use super::{HostedPlacement, ModelHostError};

pub trait HostedPairScorer: Send + Sync {
    fn score(&self, query: &str, passages: &[String]) -> Result<Vec<f32>, ModelHostError>;
    fn hosted_placement(&self) -> Option<HostedPlacement>;
    fn is_dead(&self) -> bool { false }
}
