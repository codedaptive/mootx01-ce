//! The inbound and outbound sensitivity ceiling (LOCUSKIT_SPEC §
//! FACT_SOURCE_REGRADE; S-290), over LocusKit's inbound seam
//! ([`crate::inbound_sync::InboundSyncStorage`]). Sync writes above the ceiling
//! are refused before the seam's rules. Every row-store handle, transaction and
//! observer shares the ceiling, reading it at call or event time.
//!
//! **Which tables.** The ceiling is table-agnostic: it reads `adjectiveBitmap`
//! wherever a row carries one. In the estate schema six tables do: drawers,
//! tunnels, kg_facts, proposals, associations and learned_references, all with
//! the cookbook §2.3 layout (state bits 0-5, sensitivity 6-11, exportability
//! 12-17, trust 18-23). A row without the column (diary) passes.
//!
//! **The refusals**, in order, on `insert_sync` and `upsert_sync`, on the
//! storage and inside its transactions; a refused row writes nothing:
//! 1. an `adjectiveBitmap` key under another ASCII letter case
//!    (`ConstraintViolation`, naming the column, never the key). The ceiling
//!    reads the column by exact name and SQLite folds column names, so such a
//!    key would be stored under the real column unread;
//! 2. an `adjectiveBitmap` that is not an `Int` or `Bitmap` (`TypeMismatch`,
//!    naming the column and the type, never the value): SQLite's INTEGER
//!    affinity would store text "3072" or real 3072.0 as the integer 3072,
//!    secret, past a ceiling that could not read it;
//! 3. a sensitivity field above the ceiling (`ConstraintViolation`, naming the
//!    field and that it is above the ceiling, never a value). An undeclared raw
//!    reads as secret, so it is above every ceiling below secret and is refused
//!    here, before rule 4 (50 under elevated, for example). The refusal names no
//!    value;
//! 4. a bitmap no row may hold ([`crate::fact_source_regrade::unfileable_access`]):
//!    a sensitivity off the four tiers, a trust above 6, or secret with public,
//!    I-22 (`ConstraintViolation`, naming the field, never the value). The seam
//!    refuses the same on drawers, kg_facts and tunnels with the same text;
//!    proposals, associations and learned_references reach no later rule, so
//!    this is their refusal.
//!
//! An admitted row then meets the seam's rules in the seam's order.
//!
//! **Tombstones.** `delete_sync` is forwarded unless a row it would delete is
//! held here above the ceiling, in which case it deletes nothing and returns 0
//! (every matched row is read, since one key can match a row per letter case):
//! the local copy is authoritative on this device, and a peer's tombstone for it
//! is either a stale below-ceiling snapshot's or this device's own retraction
//! reflected back (the tier-rise guard).
//!
//! **Outbound.** Values-bearing events above the current ceiling are suppressed,
//! except an update with a row key becomes one local, values-less delete with
//! no HLC or changed columns. Other values-bearing events pass unchanged.
//! Values-less updates on the six ceiling-scoped tables read every matching row
//! through the seam's row store, using the UUID and both text spellings of the
//! key. Any above-ceiling match becomes the same tombstone; a read error
//! withholds the update and logs the table and error, without row values.
//! Missing rows pass unchanged. Values-less updates outside those six tables,
//! or whose non-UUID text id cannot be read back from its derived key, still
//! reach an outbox without values. Values-less inserts and caller deletes pass;
//! blob and dirty-chain streams are unchanged. SQLite update events carry the
//! updated row when it can be paired and decoded; the filter uses those values directly.
//!
//! **Retractions (S-290).** Lowering stores the shared ceiling first, then scans
//! the named tables in order and emits above-ceiling rows as local tombstones.
//! Each reaches every live drawers subscription regardless of its event set or
//! the tombstone's table. Before the first drawers subscription they are held
//! in order and flushed to that first subscription before upstream events.
//! Once a drawers subscription has existed, delivery to none is a structured
//! stream-terminated error. Upstream disconnection finishes and deregisters that
//! output. Forwarding workers hold the seam weakly, borrowing it only while
//! handling an event, so they do not keep the base or its upstream senders alive.
//! A failed seam upgrade ends the output. After a consumer drops, its one
//! forwarding thread per subscription ends only at the next forwarded event on
//! that table, when its upstream ends, or when storage drops. PersistenceKit's observer receiver (the std
//! `mpsc::Receiver` returned by `StorageObserver::observe`) cannot report a
//! dropped consumer. A drawers hub sender is also removed at the next retraction
//! send. PersistenceKit's `ObserverHub` and GLK's `DerivedObserver` share a
//! weaker limit: a dead sender or entry remains until the next send, holding no
//! thread of its own (`ObserverHub` runs none; GLK runs one shared driver thread
//! for all its entries, not one per subscription). Swift ends its forwarding task on the stream's `onTermination`.
//! Errors stop the scan without undoing the ceiling or prior delivery.
//! Channels are unbounded, so Rust has no twin of Swift's `streamDropped` error.
//! No Rust product path constructs a sync engine on this wrapper: no Rust product
//! source outside ConvergenceKit names `FederationSyncEngine`, which Temperare's
//! `security-federation-sync-engine-rust` rule checks.
//!
//! The `Storage` forwards stay whole in one file
//! (`sensitivity_filtered_storage/sensitivity_filtered_storage_trait_impl.rs`)
//! because a type has one `impl Storage` block, which cannot be split across files.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex, Weak};

use persistence_kit::*;
use uuid::Uuid;

use crate::adjectives::AdjectiveSensitivity;
use crate::fact_source_regrade;
use crate::inbound_sync::InboundSyncStorage;

mod adjective;
mod sensitivity_retraction_error;
mod sensitivity_retraction_error_display;
mod sensitivity_retraction_error_error;
mod sensitivity_filtered_storage_struct;
mod sensitivity_filtered_storage_inherent;
mod retraction_hub;
mod retraction_hub_inherent;
mod tombstone;
mod ceiling_observer;
mod ceiling_observer_trait_impl;
mod filter_change;
mod read_error_kind;
mod exceeds_ceiling;
mod admit;
mod sensitivity_filtered_storage_trait_impl;
mod ceiling_transaction;
mod ceiling_transaction_trait_impl;
mod ceiling_rows;
mod ceiling_rows_trait_impl;

use adjective::ADJECTIVE;
pub use sensitivity_retraction_error::SensitivityRetractionError;
pub use sensitivity_filtered_storage_struct::SensitivityFilteredStorage;
use retraction_hub::RetractionHub;
use tombstone::tombstone;
use ceiling_observer::CeilingObserver;
use filter_change::filter_change;
use read_error_kind::read_error_kind;
use exceeds_ceiling::exceeds_ceiling;
use admit::admit;
use ceiling_transaction::CeilingTransaction;
use ceiling_rows::CeilingRows;

#[cfg(test)]
mod tests;
