// QueueBackend trait per QUEUEKIT_SPEC § 5 (B-1 to B-8).

mod watch_handler;
mod default_claim_batch_limit;
mod claim_gate_retry_interval;
mod queue_backend;
mod queue_backend_for_box_dyn_queue_backend;
mod queue_claim_gate;

pub(crate) use claim_gate_retry_interval::CLAIM_GATE_RETRY_INTERVAL;
pub use default_claim_batch_limit::DEFAULT_CLAIM_BATCH_LIMIT;
pub use queue_backend::QueueBackend;
pub use queue_claim_gate::QueueClaimGate;
pub use watch_handler::WatchHandler;

#[cfg(test)]
mod claim_gate_retry_interval_tests;
