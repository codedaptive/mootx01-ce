//! Snapshot registry and attestation primitives.
//!
//! A snapshot is a registry row recording WHEN (an HLC), plus
//! attestation rows recording WHAT the Merkle roots were at that HLC.
//! The registry is a PersistenceKit primitive: it knows nothing about
//! wings, drawers, or estates. Upper kits supply the subject_kind
//! and subject_id semantics.

// MARK: - Types

mod snapshot_attestation;
mod snapshot_id;
mod snapshot_record;
pub use snapshot_attestation::SnapshotAttestation;
pub use snapshot_id::SnapshotId;
pub use snapshot_record::SnapshotRecord;

// MARK: - Schema declarations

mod snapshot_attestations_table;
mod snapshot_registry_table;
pub use snapshot_attestations_table::SNAPSHOT_ATTESTATIONS_TABLE;
pub use snapshot_registry_table::SNAPSHOT_REGISTRY_TABLE;

mod attestations_table_declaration;
mod registry_table_declaration;
pub use attestations_table_declaration::attestations_table_declaration;
pub use registry_table_declaration::registry_table_declaration;

// MARK: - CRUD operations

mod corrupt_registry_value;
mod create_snapshot;
pub(crate) mod decode_registry_hlc;
mod delete_snapshot;
mod list_snapshots;
pub(crate) mod registry_order;
mod snapshot_attestations;
pub use create_snapshot::create_snapshot;
pub use delete_snapshot::delete_snapshot;
pub use list_snapshots::list_snapshots;
pub use snapshot_attestations::snapshot_attestations;
