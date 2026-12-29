use super::SourceMutationSession;
use std::sync::Arc;

/// Makes one session per source transaction.
pub trait SourceMutationObserver: Send + Sync {
    /// A fresh session for one source transaction.
    fn session(&self) -> Arc<dyn SourceMutationSession>;
}
