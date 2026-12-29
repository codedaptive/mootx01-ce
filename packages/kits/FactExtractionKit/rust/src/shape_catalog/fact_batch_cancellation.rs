/// A fact batch's cancellation, shared by the batch and whoever may cancel
/// it. Swift's batch reads its task's cancellation (`Task.isCancelled`);
/// a Rust batch has no ambient task, so it carries this flag and checks it
/// before each retried discard, before each prefetch request's stage (so the
/// prefetch calls no further model) and before each source of the per-source
/// loop. A source whose extraction has begun finishes.
#[derive(Clone, Debug, Default)]
pub struct FactBatchCancellation(std::sync::Arc<std::sync::atomic::AtomicBool>);

impl FactBatchCancellation {
    /// A flag not yet cancelled.
    pub fn new() -> Self { Self::default() }
    /// Cancels the batch; every clone sees it.
    pub fn cancel(&self) { self.0.store(true, std::sync::atomic::Ordering::Release); }
    /// Whether the batch was cancelled.
    pub fn is_cancelled(&self) -> bool { self.0.load(std::sync::atomic::Ordering::Acquire) }
}
