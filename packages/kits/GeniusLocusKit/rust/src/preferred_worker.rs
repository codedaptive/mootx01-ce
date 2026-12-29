//! GLK-owned cross-device producer selection and metadata-only claims.
//! QueueKit still owns local per-source leases; accepted derivations still own
//! read visibility. This module never loads or downloads a model.

/// Keep the estate wire independent of SubstrateTypes' optional serde feature.
/// PackedHLC is ConvergenceKit's JSON adapter for the estate wire:
/// physicalTime (i64), logicalCount (i32), nodeID (i32).
mod record_revision_json;
mod coordination_policy;
mod device_execution_mode;
mod device_execution_preference;
mod feature_preference;
mod preferred_producer;
mod preferred_worker_decision;
mod preferred_worker_store;
mod provider_registration;
mod provider_upgrade_mode;
mod provider_upgrade_policy;
mod provider_upgrade_state;
mod provider_upgrade_target;
mod provider_upgrade_ticket;
mod qualified_worker_profile;
mod work_claim;
mod worker_execution;
mod worker_fallback;
mod worker_readiness;
mod worker_resource_class;

pub use coordination_policy::CoordinationPolicy;
pub use device_execution_mode::DeviceExecutionMode;
pub use device_execution_preference::DeviceExecutionPreference;
pub use feature_preference::FeaturePreference;
pub use preferred_producer::preferred_producer;
pub use preferred_worker_decision::PreferredWorkerDecision;
pub use preferred_worker_store::PreferredWorkerStore;
pub use provider_registration::ProviderRegistration;
pub use provider_upgrade_mode::ProviderUpgradeMode;
pub use provider_upgrade_policy::ProviderUpgradePolicy;
pub use provider_upgrade_state::ProviderUpgradeState;
pub use provider_upgrade_target::provider_upgrade_target;
pub use provider_upgrade_ticket::ProviderUpgradeTicket;
pub use qualified_worker_profile::QualifiedWorkerProfile;
pub use work_claim::WorkClaim;
pub use worker_execution::WorkerExecution;
pub use worker_fallback::WorkerFallback;
pub use worker_readiness::WorkerReadiness;
pub use worker_resource_class::WorkerResourceClass;
