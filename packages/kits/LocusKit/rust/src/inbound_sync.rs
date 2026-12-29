// Index file: the module doc, `mod` lines and re-exports that keep every `inbound_sync::` path; over 150 lines for that reason.
//! LocusKit's inbound sync seam (LOCUSKIT_SPEC § INBOUND_DEVICE_LOCAL_BITS):
//! the one rule for the operational bits an inbound sync row may not carry from
//! the peer, because they describe work done on THIS device.
//!
//! [`device_local_bits`] is the rule; [`InboundSyncStorage`] is a `Storage`
//! wrapper that applies it on every sync-tagged write (`insert_sync`,
//! `upsert_sync`, on the storage and inside its transactions), refuses a write
//! to a drawer this device erased (R-7, below), checks a peer's drawer
//! tombstone against S-3 (below), and forwards everything else. The sensitivity
//! ceiling ([`crate::sensitivity_filtered_storage::SensitivityFilteredStorage`])
//! is built over it, so the ceiling's refusals run first, on every table, and
//! the rows it admits meet these rules. ConvergenceKit's `FederationSyncEngine`
//! sits below LocusKit and applies rows into whatever `Storage` its caller
//! passes, so a composition reaches the ceiling and the rule by passing the
//! ceiling (or a wrapper over it, such as GLK's `DerivationSyncStorage`). No
//! Rust product path constructs a sync engine today; the GLK sync tests compose
//! it that way.
//!
//! **drawers** (mask [`DRAWER_MASK`]). Bit 27 says span rows exist in
//! this device's `vectors` table, which does not sync; bits 28 and 29 say what
//! this device settled under its own active recipe and its own acceptance.
//! - The local row holds the same `content` and content kind (bits 6-11): its
//!   own masked bits stay, whatever the peer sent.
//! - A new row, or one whose content or content kind changed: the masked bits
//!   arrive clear, so the work is owed here.
//! - A row that changes `content` without sending `operationalBitmap` has the
//!   stored masked bits cleared. Without `content` an upsert leaves the stored
//!   content in place, so that counts as the same content.
//! - A drawers row with no `id` passes through unchanged once its operational
//!   bitmap is type-checked (the storage refuses it).
//!
//! **drawers, vault-class bit 30** (`DrawerFeatureFlags::IS_VAULT_CLASS`) is
//! not device-local: it says where the content came from (vault import), which
//! is true on every device, so a peer's set bit arrives with the row. It is
//! sticky the other way: when the stored row carries it and the peer's bitmap
//! does not, it stays set. Because it is sticky, a peer's row that lacks the
//! mark cannot strip the privacy mark that keeps the drawer's text away from the
//! cloud Jev judge. Nothing in the product clears bit 30.
//!
//! **drawers, the vault-import rule** ([`crate::vault_import_rule`],
//! LOCUSKIT_SPEC § operationalBitmap bit 30, The vault-import rule): an inbound drawer whose bitmap as it will be stored matches the rule
//! (capture channel `ImportedFile`, actor not the JSON or palace importer) and
//! lacks bit 30 is stored with bit 30 set, so a vault drawer synced from a peer
//! that did not set the mark arrives marked. The actor is the sent `addedBy`,
//! else the stored row's (an absent one matches, as the rule reads it). A stored
//! row the rule matches (its own bits and actor) is marked whatever the peer
//! sends, so a write that changes the actor or the channel cannot take an
//! unmarked vault drawer out of the rule. It applies to a sent bitmap and, when
//! none is sent, to the stored bitmap the row keeps. A new row with no bitmap
//! takes the column default, whose channel is not `ImportedFile`. The seam only
//! adds bit 30, never clears it. No in-tree Rust product path wraps a sync
//! engine's storage in this seam today (see above), so on Rust the Jev gate's
//! own reading of the rule is what keeps such a row's text on the device.
//!
//! **drawers, ever-accepted bit 31** (`DrawerFeatureFlags::EVER_ACCEPTED`,
//! LOCUSKIT_SPEC § S-3 protects the row) is carried the same way and is sticky: a held bit stays when
//! the peer's bitmap lacks it, and a drawer whose incoming or stored state is
//! accepted is stored with it, so a row accepted on, or moved out of accepted
//! by, a peer whose bitmap lacks the bit still arrives protected from expunge. A
//! new row with no bitmap sent gains it when its incoming state is accepted. The
//! seam only adds bit 31, never clears it.
//!
//! **kg_facts** (bit 14 `KGFact::FACT_VECTORS_INDEXED_FLAG`). An ACTIVE row
//! (`adjectiveBitmap & 0x3F` is currently believed: declared Cluster A, raws 0-3)
//! arrives with the bit clear, so the span-encode duty pays its vectors here;
//! a RETIRED row arrives with it set, handing it to the retired-fact sweep. A
//! row carrying no `adjectiveBitmap` is read as active.
//!
//! **Refusal.** On both tables an `operationalBitmap` of any type other than
//! `Int` or `Bitmap` is refused with `StorageError::TypeMismatch`, because
//! storage coercion (SQLite INTEGER affinity) would otherwise store a text or
//! real number as the peer's bits. The error names the type sent, never the
//! value. The federation engine counts a refused record as a conflict, logs
//! its table and key, and moves past it, so the row is dropped, not retried.
//!
//! The rewritten value goes through the sync-tagged write, so it is never
//! echoed back to the peer. Every other column and table passes unchanged.
//!
//! **Source re-grade.** An admitted drawer row that changes any access field
//! (bits 6-23) of a drawer this device holds, or a drawer it does not hold yet
//! whose facts arrived first (those take the stricter of each side), is a
//! peer's source re-grade (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE). `kg_facts` sync
//! append-only, so the peer's re-graded fact rows never land here; the drawer
//! row does. The seam re-derives this device's copies of the drawer's facts and
//! appends one audit event per fact written (and, when the row tightens the
//! drawer's access, contests the accepted copies it reaches, one demotion event
//! each: LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts), stamped
//! by the estate clock the drawer store stamps from (`estate_stamp`, one
//! generator per estate), in the same transaction as
//! the drawer write: the caller's block, or one the seam opens on a direct
//! write, so a refusal leaves nothing written whatever the engine's conflict
//! policy. A `kg_facts` row arriving for the first time takes the stricter of
//! its sent access and its held source's
//! ([`crate::fact_source_regrade::normalized_arrival`]); an accepted row that
//! this tightens is filed contested, with its demotion event in the same
//! transaction as the insert. The same rule records a new kg_facts row's
//! filed-access floor (operational bits 17-36): the stricter of the sender's
//! floor and the fields it is filed stricter than its held source (LOCUSKIT_SPEC
//! § FACT_SOURCE_REGRADE, Floor, Arrived); an upsert of a held row keeps the held floor and is raised to it. An
//! `adjectiveBitmap` that is not an `Int` or `Bitmap`, whose sensitivity field
//! is not one of the four tiers, whose trust field is not a declared trust raw
//! (0-6), or that is secret and public together (I-22), is refused on both
//! tables before any write
//! ([`crate::fact_source_regrade::readable_adjective`]).
//!
//! **S-3 at the seam** (LOCUSKIT_SPEC § S-3). A peer's erase of
//! a drawer this device knows was ever accepted (accepted now, bit 31, or an
//! accepted state in this device's audit trail) is refused inside the
//! transaction that would apply it. A peer's erase is a tombstone (`delete_sync`,
//! a hard delete) or an inbound drawer row that carries an erase marker: a
//! tombstoned state (a peer's expunge) or a non-null `tombstonedAt`. The held
//! drawer is read by every spelling of the sent id. Every row the predicate
//! matches is read; a row already gone here (either marker) is skipped, as the
//! local expunge skips a tombstoned target. The refusal is
//! `StorageError::ConstraintViolation` carrying [`EVER_ACCEPTED_ERASE_REFUSAL`],
//! so the engine counts the record as a conflict and writes nothing, the
//! tombstone HLC included.
//!
//! **R-7 at the seam** (ruling R-7). A sync-tagged write (`insert_sync`,
//! `upsert_sync`) to a drawer this device erased is refused, whatever HLC the
//! engine applied it under (the seam never sees one). A drawer is erased here
//! when its id, in any spelling ([`crate::id_binding::text_id_spellings`]), is
//! in `erasure_ledger`, where the local expunge records the stored row's id,
//! or when a local drawers row with that id is gone (state tombstoned, or
//! `tombstonedAt` set). A row that is itself an erase marker for such a drawer
//! is also refused: the drawer is already gone here. Every inbound drawers write
//! runs in one transaction (the caller's block, or one the seam opens), and the
//! guard reads inside it, before S-3 and before the write. The refusal is
//! `StorageError::ConstraintViolation` carrying [`ERASED_DRAWER_WRITE_REFUSAL`];
//! nothing is written, so the scrubbed row and the ledger stay as they are, and
//! the engine counts the record as a conflict and moves past it. A peer's erase
//! marker that passes the guard and S-3 is applied, and its id, as sent (a
//! `Uuid` value as its uppercase text), is recorded in `erasure_ledger` in the
//! same transaction, stamped by the estate clock; so a later peer `delete_sync`
//! that removes the tombstoned row leaves the drawer erased here, and a pre-erase
//! copy is still refused. An erase marker whose id is neither text nor a `Uuid`
//! is refused with `StorageError::TypeMismatch` (column `id`, expected `Text`,
//! the type sent); one that must be ledgered on an estate with no readable
//! `estate_uuid` (which keys the clock) is refused with a `ConstraintViolation`
//! carrying [`ERASE_LEDGER_NO_ESTATE_REFUSAL`]. Both refusals, and every other
//! step that can fail, come before the write, and the ledger entry is inserted
//! before the write too: an entry that outlives a failed write keeps the drawer
//! erased, a write that outlived its entry would not. An erase marker for a
//! drawer with no local row is applied and ledgered too: the erase wins.
//! A peer's `delete_sync` on `drawers` is not a content write and the write
//! guard does not apply, but every row it matches that is already gone here
//! (either marker) has its stored id recorded in `erasure_ledger` in the
//! delete's transaction (the caller's block, or one the seam opens), with the
//! same stamp, the same id-type refusal and the same no-estate refusal, before
//! the delete; so a drawer tombstoned by a peer erase that carries no ledger
//! entry stays erased once its row is gone. A live row it deletes is not
//! ledgered. A base whose schema declares no `erasure_ledger` reads no drawer as
//! ledgered and records no erase; the tombstone check still runs. Whether the
//! table is there is asked of the base (`Storage::table_exists`) once, before
//! the write's or delete's transaction opens, never inside it: on PostgreSQL
//! the probe takes a second pool connection and reads another snapshot. The
//! answer is carried into the transaction ([`InboundScope`]). No error text is
//! read (settled rule S-205): with the table present, every ledger read error
//! propagates and refuses the write, and a probe that fails refuses it too, with
//! nothing written. Every backend, PostgreSQL included, takes the same rule.
//!
//! **tunnels.** A tunnels row is refused before any write when it sends
//! `adjectiveBitmap` under another letter case, or by the same four refusals as
//! drawers and kg_facts, I-22 included (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE,
//! Receiver, Tunnels)
//! ([`crate::fact_source_regrade::readable_adjective`]); it carries no re-grade.
//!
//! The `Storage` forwards stay whole in one file
//! (`inbound_sync/inbound_sync_storage_trait_impl.rs`) because a type has one
//! `impl Storage` block, which cannot be split across files.

use std::collections::BTreeMap;
use std::sync::Arc;

use persistence_kit::*;
use substrate_types::RowState;

use crate::drawer_operational::DrawerFeatureFlags;
use crate::declared_state_raws;
use crate::fact_source_regrade;
use crate::kg_fact::KGFact;

pub use crate::clock_refusal::CLOCK_EXHAUSTED_REFUSAL;
pub(crate) use crate::clock_refusal::clock_refusal;

mod ever_accepted_erase_refusal;
mod erased_drawer_write_refusal;
mod erase_ledger_no_estate_refusal;
mod erasure_ledger;
mod drawer_mask;
mod device_local_bits;
mod bits;
mod inbound_sync_storage;
mod inbound_sync_storage_inherent;
mod inbound_sync_storage_trait_impl;
mod inbound_transaction;
mod inbound_transaction_trait_impl;
mod regrade_plan;
mod inbound_rows;
mod inbound_scope;
mod inbound_rows_regrade;
mod inbound_rows_write_sync;
mod inbound_rows_delete_sync;
mod expunged_drawer;
mod drawer_id_spellings;
mod ledger_id;
mod gone_here;
mod refuse_write_to_erased;
mod refuse_erase_of_ever_accepted;
mod adjective;
mod inbound_rows_trait_impl;

pub use ever_accepted_erase_refusal::EVER_ACCEPTED_ERASE_REFUSAL;
pub use erased_drawer_write_refusal::ERASED_DRAWER_WRITE_REFUSAL;
pub use erase_ledger_no_estate_refusal::ERASE_LEDGER_NO_ESTATE_REFUSAL;
use erasure_ledger::ERASURE_LEDGER;
pub use drawer_mask::DRAWER_MASK;
pub use device_local_bits::device_local_bits;
use bits::bits;
pub use inbound_sync_storage::InboundSyncStorage;
use inbound_transaction::InboundTransaction;
use regrade_plan::RegradePlan;
use inbound_rows::InboundRows;
use inbound_scope::InboundScope;
use expunged_drawer::expunged_drawer;
use drawer_id_spellings::drawer_id_spellings;
use ledger_id::ledger_id;
use gone_here::gone_here;
use refuse_write_to_erased::refuse_write_to_erased;
use refuse_erase_of_ever_accepted::refuse_erase_of_ever_accepted;
use adjective::adjective;

#[cfg(test)]
mod test_support;
/// S-3 at the seam (LOCUSKIT_SPEC § S-3): a peer's erase of a drawer this device knows
/// was ever accepted is refused, a tombstone (`delete_sync`) or a drawer row sent
/// tombstoned (a peer's expunge), on the storage and inside a transaction; a
/// drawer never accepted here takes both.
#[cfg(test)]
mod ever_accepted_erase_tests;
