//! Manifest-backed implementations of the dreaming and maintenance policy
//! stores. They read and write the estate manifest through GLK's per-estate
//! metadata verbs (`EstateCoordinator::meta` / `set_meta`), so policy and
//! daemon cycle state survive a process restart without NeuronKit touching
//! the substrate store (B-1).
//!
//! Both stores are generic over `CoordinatorAccess`: the governor passes its
//! shared `Arc<Mutex<EstateCoordinator>>` (each call takes the lock), and a
//! caller that already holds the coordinator guard passes `&EstateCoordinator`.
//! A `load_value` read returns `None` on any GLK error, an unreachable
//! coordinator or a value that does not decode. The dreaming store's
//! `try_load_policy` returns `Err` for a GLK error or an unreachable
//! coordinator, and `Ok(None)` for an absent or undecodable value. A save is
//! best-effort and drops every failure, including GLK's refusal to write to a
//! quiesced or draining estate. GLK owns
//! the durable storage; NeuronKit owns the typed serialization of what goes in
//! it (Interface Rules: features owned at the lowest level).

mod coordinator_access;
mod coordinator_access_for_arc_mutex;
mod coordinator_access_for_ref;
mod estate_manifest_dreaming_policy_store;
mod estate_manifest_maintenance_policy_store;
mod load_value;
mod save_value;
mod try_load_value;

pub use coordinator_access::CoordinatorAccess;
pub use estate_manifest_dreaming_policy_store::EstateManifestDreamingPolicyStore;
pub use estate_manifest_maintenance_policy_store::EstateManifestMaintenancePolicyStore;

/// Namespaced manifest keys for NeuronKit daemon state. Namespaced to
/// avoid collision with the typed v1 manifest keys.
mod keys {
    pub const DREAMING_POLICY: &str = "neuronkit.dreaming.policy";
    pub const DREAMING_BANDIT: &str = "neuronkit.dreaming.bandit";
    pub const DREAMING_STATE: &str = "neuronkit.dreaming.state";
    pub const MAINTENANCE_POLICY: &str = "neuronkit.maintenance.policy";
    pub const MAINTENANCE_STATE: &str = "neuronkit.maintenance.state";
}
