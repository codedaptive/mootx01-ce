// api_payloads.rs — payload structs for the moot-mgr loopback HTTP read-API.
//
// These shapes are the read-plane route payloads (MOOT_MGR_SPEC §13, Routes;
// MOOT_MGR_INTERFACE §6, HTTP read routes), consumed by the web dashboard.
// The serde field names are the wire
// keys this port emits. The Swift host's twin is
// the payload files in `apps/moot-mgr/Sources/MootManager/`, one per type, such as
// `ServerPayload.swift` and `GraphPayload.swift`. `make conformance` checks
// public-type parity only; no cross-port byte comparison of these payloads is
// wired in.
//
// CONTENT-SAFETY INVARIANT (MOOT_MGR_SPEC §13, HTTP read plane): every field here is
// metadata only — counts, enums, ISO-8601 timestamps, booleans, identifiers. No
// rung/memory content is ever projected onto a read payload.
//
// Timestamps are emitted as ISO-8601 UTC TEXT (matching the store's on-disk
// format) so the wire format is stable and human-readable, never epoch floats.
// The one exception is the compact edge's `born` and `dead` suffix, which are
// integer second offsets from `edgeTimeOrigin`, not text.
//
// Each payload is in its own file under `api_payloads/`; this file declares them and
// re-exports each one, so every payload is reachable as `crate::api_payloads::X`.

mod aria_community_descriptor;
mod aria_fold_descriptor;
mod compact_edge;
mod compact_edge_edge_type_ordinal;
mod compact_edge_serialize;
mod config_payload;
mod control_result;
mod control_result_new;
mod dropbox_summary_payload;
mod encode_sorted;
mod estate_payload;
mod estates_payload;
mod event_payload;
mod events_payload;
mod graph_analytic_payload;
mod graph_bridge_payload;
mod graph_community_payload;
mod graph_edge_payload;
mod graph_fold_payload;
mod graph_node_payload;
mod graph_payload;
mod lattice_address_payload;
mod lattice_snapshot_payload;
mod lexicon_payload;
mod queue_stats;
mod server_payload;
mod stored_graph_payload;
mod topology_epoch_seconds;
#[cfg(test)]
mod compact_time_tests;

pub use aria_community_descriptor::AriaCommunityDescriptor;
pub use aria_fold_descriptor::AriaFoldDescriptor;
pub use compact_edge::CompactEdge;
pub use config_payload::ConfigPayload;
pub use control_result::ControlResult;
pub use dropbox_summary_payload::DropboxSummaryPayload;
pub use encode_sorted::encode_sorted;
pub use estate_payload::EstatePayload;
pub use estates_payload::EstatesPayload;
pub use event_payload::EventPayload;
pub use events_payload::EventsPayload;
pub use graph_analytic_payload::GraphAnalyticPayload;
pub use graph_bridge_payload::GraphBridgePayload;
pub use graph_community_payload::GraphCommunityPayload;
pub use graph_edge_payload::GraphEdgePayload;
pub use graph_fold_payload::GraphFoldPayload;
pub use graph_node_payload::GraphNodePayload;
pub use graph_payload::GraphPayload;
pub use lattice_address_payload::LatticeAddressPayload;
pub use lattice_snapshot_payload::LatticeSnapshotPayload;
pub use lexicon_payload::LexiconPayload;
pub use queue_stats::QueueStats;
pub use server_payload::ServerPayload;
pub use stored_graph_payload::StoredGraphPayload;
pub(crate) use topology_epoch_seconds::topology_epoch_seconds;
