//! FederationSyncEngine: Ed25519-authenticated peer-to-peer
//! backend.
//!
//! Transport is pluggable behind the `Relay` trait. `FederationRelay`
//! is the in-process implementation used for local peering and tests.
//!
//! All envelopes are signed at push and verified at pull. Schema
//! and kit mismatch reject the record. Conflict resolution
//! follows the per-table ConflictPolicy on the local manifest.

use crate::engine::SyncEngine;
use crate::record::{ColumnHLCMap, PackedHLC, SyncEventKind, SyncRecord, SyncValueMap};
use crate::types::{AppliedBatch, ConflictPolicy, SyncDirection, SyncedTable, SyncError, SyncEvent, SyncManifest, SyncReceipt, SyncResult, SyncState};
use substrate_types::hlc::{HLC, HLCGenerator};
use ed25519_dalek::{
    Signature, Signer, SigningKey, Verifier, VerifyingKey, PUBLIC_KEY_LENGTH, SECRET_KEY_LENGTH,
    SIGNATURE_LENGTH,
};
use getrandom::SysRng;
use rand_core::UnwrapErr;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use uuid::Uuid;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::thread::JoinHandle;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use persistence_kit::{
    in_list_chunks, ChangeOrigin, Column, IsolationLevel, OrderClause, RowStore, Storage,
    StorageError, StorageEvent, StoragePredicate, StorageResult, StorageTransaction,
    TableChange, TypedValue,
};

// Over 150 lines: below are only the `mod` lines for the pieces in
// `federation/` and the re-imports that keep every `federation::` name
// resolving; no code lives here.
mod mint_batch_hlc;
mod outbound_fence;
#[cfg(feature = "test-support")]
mod seed_hlc_generator;
#[cfg(feature = "test-support")]
pub mod test_support;
mod apply_failure;
mod apply_record;
mod authorized_outbox_batch;
mod box_err_to_storage_err;
mod change_to_record;
mod clear_fed_column_hlcs;
mod engine_accept_pairing_proposal;
mod engine_emit;
mod engine_enable_steps;
mod engine_enqueue;
mod engine_new;
mod engine_pair;
mod engine_start_observers;
mod engine_state;
mod engine_stop_observers;
mod ensure_fed_sync_meta_table;
mod envelope_signing_bytes;
mod fed_outbox_append;
mod fed_outbox_confirm;
mod fed_outbox_delete_entries;
mod fed_outbox_entry;
mod fed_outbox_read_batch;
mod fed_pending_skew_delete_entries;
mod fed_side_table_delete_by_key;
mod fed_skew_delete_older_than;
mod fed_skew_enqueue;
mod fed_skew_entry_id;
mod fed_skew_queue_cap;
mod fed_skew_replay;
mod fed_sync_schema_declaration;
mod fed_tables;
mod federation_relay;
mod federation_relay_relay;
mod federation_sync_engine;
mod federation_sync_engine_drop;
mod federation_sync_engine_sync_engine;
mod field_lww_merge;
mod gc_if_due;
mod gc_sentinel_keys;
mod iso8601_utc_from_secs;
mod iso8601_utc_now;
mod load_or_mint_identity;
mod local_identity;
mod log_refused_record;
mod now_millis;
mod outbound_strip_change;
mod paired_peer;
mod payload_kind;
mod payload_row_predicate;
mod peer_identity;
mod read_fed_column_hlcs;
mod read_fed_sync_hlc;
mod read_fed_tombstone_hlc;
mod read_gc_sentinel_ms;
mod relay;
mod signed_envelope;
mod tombstone_compact;
mod tombstone_gc_interval_ms;
mod tombstone_gc_retention_secs;
mod tombstone_wins;
mod verify_signature;
mod write_fed_column_hlcs;
mod write_fed_sync_hlc;
mod write_fed_tombstone_hlc;
mod write_gc_sentinel_ms;
mod write_peer;
#[cfg(test)]
mod observer_log_lines;
#[cfg(test)]
mod refusal_log_tests;
#[cfg(test)]
mod outbound_strip_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod refused_tombstone_tests;
#[cfg(test)]
mod declared_reads_tests;
#[cfg(test)]
mod append_only_insert_only_tests;
#[cfg(test)]
mod ladder_end_tests;
#[cfg(test)]
mod drop_by_key_tests;
#[cfg(test)]
mod change_to_record_tests;
#[cfg(test)]
mod mint_batch_hlc_tests;
#[cfg(test)]
mod expunge_fence_tests;

pub use envelope_signing_bytes::envelope_signing_bytes;
pub use fed_outbox_delete_entries::fed_outbox_delete_entries;
pub use fed_pending_skew_delete_entries::fed_pending_skew_delete_entries;
pub use federation_relay::FederationRelay;
pub use federation_sync_engine::FederationSyncEngine;
pub use load_or_mint_identity::load_or_mint_identity;
pub use local_identity::LocalIdentity;
pub use outbound_fence::fed_outbound_fence_entries;
pub use paired_peer::PairedPeer;
pub use payload_kind::PayloadKind;
pub use peer_identity::PeerIdentity;
pub use relay::Relay;
pub use signed_envelope::SignedEnvelope;
pub use tombstone_gc_interval_ms::TOMBSTONE_GC_INTERVAL_MS;
pub use tombstone_gc_retention_secs::TOMBSTONE_GC_RETENTION_SECS;
pub use verify_signature::verify_signature;
pub use fed_sync_schema_declaration::fed_sync_schema_declaration;

use apply_failure::ApplyFailure;
use apply_record::apply_record;
use authorized_outbox_batch::authorized_outbox_batch;
use box_err_to_storage_err::box_err_to_storage_err;
use change_to_record::change_to_record;
use clear_fed_column_hlcs::clear_fed_column_hlcs;
use engine_state::EngineState;
use ensure_fed_sync_meta_table::ensure_fed_sync_meta_table;
use fed_outbox_append::fed_outbox_append;
use fed_outbox_confirm::fed_outbox_confirm;
use fed_outbox_entry::FedOutboxEntry;
use fed_outbox_read_batch::fed_outbox_read_batch;
use fed_side_table_delete_by_key::fed_side_table_delete_by_key;
use fed_skew_delete_older_than::fed_skew_delete_older_than;
use fed_skew_enqueue::fed_skew_enqueue;
#[cfg(test)]
use fed_skew_entry_id::fed_skew_entry_id;
#[cfg(test)]
use fed_skew_queue_cap::FED_SKEW_QUEUE_CAP;
use fed_skew_replay::fed_skew_replay;
use fed_tables::{
    FED_IDENTITY_TABLE, FED_OUTBOX_TABLE, FED_PEERS_TABLE, FED_PENDING_SKEW_TABLE, FED_SYNC_META_COLS_TABLE,
    FED_SYNC_META_TABLE,
};
use field_lww_merge::field_lww_merge;
use gc_if_due::gc_if_due;
use gc_sentinel_keys::{GC_SENTINEL_PRIMARY_KEY, GC_SENTINEL_TABLE_NAME};
use iso8601_utc_from_secs::iso8601_utc_from_secs;
use iso8601_utc_now::iso8601_utc_now;
use log_refused_record::log_refused_record;
use mint_batch_hlc::mint_batch_hlc;
use now_millis::now_millis;
#[cfg(test)]
use observer_log_lines::OBSERVER_LOG_LINES;
use outbound_fence::{filter_fenced_outbound, read_fed_outbound_fences, FED_OUTBOUND_FENCE_TABLE};
use outbound_strip_change::outbound_strip_change;
use payload_row_predicate::payload_row_predicate;
use read_fed_column_hlcs::read_fed_column_hlcs;
use read_fed_sync_hlc::read_fed_sync_hlc;
use read_fed_tombstone_hlc::read_fed_tombstone_hlc;
use read_gc_sentinel_ms::read_gc_sentinel_ms;
use tombstone_compact::tombstone_compact;
use tombstone_wins::tombstone_wins;
use write_fed_column_hlcs::write_fed_column_hlcs;
use write_fed_sync_hlc::write_fed_sync_hlc;
use write_fed_tombstone_hlc::write_fed_tombstone_hlc;
use write_gc_sentinel_ms::write_gc_sentinel_ms;
use write_peer::write_peer;
