use super::{HostedPlacement, HostedTextKind, ModelHostError};

pub trait HostedSpanEncoder: Send + Sync {
    fn encode(&self, texts: &[String], kind: HostedTextKind) -> Result<Vec<Vec<f32>>, ModelHostError>;
    fn hosted_placement(&self) -> Option<HostedPlacement>;
    fn is_dead(&self) -> bool { false }
}
