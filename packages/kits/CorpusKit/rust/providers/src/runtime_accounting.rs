//! Callback-only bridge from native CorpusKit providers to the process-owned
//! ModelRuntimeKit external-allocation ledger.

mod callbacks;
mod external_model_resource_estimate;
mod runtime_accounted_pair_scorer;
mod runtime_accounted_span_encoder;
mod runtime_model_accounting_context;
mod runtime_model_allocation_lease;
#[cfg(test)]
mod dead_reason_tests;

pub use external_model_resource_estimate::ExternalModelResourceEstimate;
pub(crate) use runtime_accounted_pair_scorer::RuntimeAccountedPairScorer;
pub(crate) use runtime_accounted_span_encoder::RuntimeAccountedSpanEncoder;
pub use runtime_model_accounting_context::RuntimeModelAccountingContext;
pub(crate) use runtime_model_allocation_lease::RuntimeModelAllocationLease;
