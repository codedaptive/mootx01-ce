// Index file: the module doc, `mod` lines and re-exports that keep every `fact_source_regrade::` path; over 150 lines for that reason.
//! The source re-grade cascade (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE).
//!
//! A fact takes its access policy from its source when it is filed
//! (`KGFact::normalized_for_source`, `add_kg_fact` callers). A change to any
//! access field of the source afterwards is its own audited event: it
//! re-derives the access fields of every fact whose evidence is that source.
//!
//! - **Trigger.** A drawer adjective write whose access fields ([`ACCESS_MASK`],
//!   bits 6-23: sensitivity, exportability, trust) differ before and after, so
//!   a source made private takes its facts with it. A state or flag change
//!   alone (bits 0-5, 24-63) does not trigger it.
//! - **Scope.** Every `kg_facts` row with `sourceDrawerID` equal to the source
//!   whose state is active, pending or contested (raw below
//!   `RowState::Accepted`). When the source write tightens its access
//!   ([`tightens`]), its accepted facts are in scope too
//!   (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts): each one
//!   the re-grade would tighten leaves accepted for contested (the cookbook
//!   §9.3 edge `δ(accepted, mutate.contest) = contested`), with its own audit
//!   event, and then takes the stricter of its own access and the source's on
//!   each field ([`stricter`]), so it never widens. An accepted fact is
//!   audit-grade: S-1 and S-4 bind its trust and sensitivity, so the source's
//!   access is never written onto it while it is accepted, and the tightening
//!   is never refused for its sake. A relaxing write never touches an accepted
//!   fact. Retired rows (superseded, decayed, withdrawn, expired, rejected,
//!   tombstoned) keep what they have: they are not served, and a refresh that
//!   inherits a withdrawn id never revives the row. Every written fact is
//!   active, pending or contested, so the only invariant a re-grade can meet is
//!   I-22, which a source admitted by the gate already satisfies: a local
//!   re-grade is never refused.
//! - **What it writes.** The fact's access fields, adjective bits 6-23
//!   ([`ACCESS_MASK`]: sensitivity, exportability, trust), become the stricter
//!   on each field of the source's ([`regraded`]) and the fact's filed-access
//!   floor ([`floor`]; LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor): a tightening reaches every
//!   fact, and a relaxation lowers a fact as far as its source, except on the
//!   fields this device filed it stricter than its source, which stop at the
//!   floor. A demoted accepted fact instead takes the stricter of its own access
//!   and the source's. The whole triple is re-derived whichever field changed:
//!   a fact that kept an older exportability next to a newly secret sensitivity
//!   would break I-22; [`stricter`] keeps I-22 by filing public only when both
//!   sides are. Besides a demotion's state field (bits 0-5) and the floor, bits
//!   24-63 of the adjective, the rest of the operational bitmap (review bit 15
//!   included), provenance and every other column are never written. A fact
//!   already equal is not written, unless its floor alone needs recording
//!   (Floor).
//! - **Floor (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor).** KGFact operational bits 17-36
//!   ([`KGFact::ACCESS_FLOOR_MASK`]) record, per access field, the value this
//!   device filed the fact with where it filed it stricter than its source. A
//!   field with no floor holds its laxest value ([`LAXEST_ACCESS`]: sensitivity
//!   normal, exportability public, trust raw 0), so the merge passes it through
//!   and the fact follows its source both ways there. An unrecorded floor reads
//!   as the fields where the fact is stricter than its source before the write
//!   ([`stricter_fields`]); the first re-grade to read it records it, in a write
//!   of its own when the access is left equal and a field is floored. An
//!   arriving fact's floor is the stricter of the sender's floor and the fields
//!   where it is filed stricter than its held source ([`normalized_arrival`]).
//!   A demoted fact's floor is the access it held while accepted, on every
//!   field (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Floor, Demoted).
//! - **Audit.** One event per written fact, verb [`VERB`], and before it, for a
//!   demoted fact, one [`DEMOTION_VERB`] event that moves the state field,
//!   records the floor and names the source change. Each event's operational
//!   bitmaps show the floor it recorded. The demotion event is admitted by the
//!   write gate ([`demotion_event`]; LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope,
//!   Accepted facts): `audit_gate::admit` on
//!   `Contest`, the lifecycle table's `(Accepted, Contest)` edge, with the event
//!   name [`DEMOTION_VERB`] and its reason, against [`demotion_vocabulary`],
//!   which declares the floor bits. The floor repair (`re_derived_floor`) keys on
//!   that name. The written row passes the same table check through [`demoted`]
//!   (LOCUSKIT_SPEC § FACT_SOURCE_REGRADE, Scope, Accepted facts). The
//!   derivation receiver's contested-agrees rule
//!   ([`stored_access_agrees`]) reads the stored state alone, not the event. The
//!   re-grade event is admitted through `audit_gate::admit` on `Mutate`, with
//!   event name [`VERB`] and the gate's content id (ruling R-279). It moves no
//!   state: active, pending or contested stays as it is; an accepted fact is
//!   demoted to contested first. The gate's `Mutate` self-loops admit those
//!   states, and `covered_facts` selects no Cluster-B or Cluster-C facts. The
//!   writes are the changed basis and floor slots of [`demotion_vocabulary`];
//!   the gate checks their values and the written bitmap's forbidden
//!   combinations. Its returned bitmap triple must match the row to be stored.
//!   The anchor is the source's udc and QID, as `accept_kg_fact` uses. Every
//!   event carries its own
//!   HLC: the audit cursor (`AuditLog::iterate`) is exclusive across ties, so
//!   events that shared a stamp could be skipped at a page boundary.

use std::collections::BTreeMap;

use persistence_kit::*;
use substrate_kernel::bit_field;
use substrate_lib::audit_gate::{self, Column as GateColumn, FieldSlot, FieldWrite, Vocabulary, VocabularyError};
use substrate_lib::row_state::{validate, BitmapFields};
#[doc(hidden)]
pub use substrate_lib::verbs::LatticeAnchor;
use substrate_types::hlc::HLC;
use substrate_types::row_state::{RowStateError, RowVerb};
use substrate_types::RowState;

use crate::drawer_store_inmemory::pk_audit_event_from;
use crate::kg_fact::KGFact;

mod backfill_accepted;
mod verb;
mod demotion_verb;
mod upgrade_actor;
mod inbound_actor;
mod refusal_prefix;
mod state_field;
mod access_mask;
mod sensitivity_tiers;
mod trust_values;
mod triggers;
mod tightens;
mod stricter;
mod demoted;
mod access_floor_slot;
mod demotion_vocabulary;
mod demotion_event;
mod refusal_kind;
mod regraded;
mod laxest_access;
mod stricter_fields;
mod floor;
mod readable_floor;
mod floor_held;
mod recording_floor;
mod without_trust;
mod without_i22;
mod sensitivity_rank;
mod is_public;
mod arrived;
mod stored_access_agrees;
mod governed_columns;
mod tunnel_governed_columns;
mod refuse_case_variant_columns;
mod covers;
mod is_accepted;
mod declared_state;
mod bits;
mod text;
mod covered_facts;
mod readable_adjective;
mod undeclared_access;
mod unfileable_access;
mod arrival_demotion;
mod normalized_arrival;
mod outcome;
mod outcome_inherent;
mod demotion_reason;
mod apply;
mod source_row;
mod fact_write;
mod fact_event;
mod write;
mod floor_read_today_note;
mod trail_cleared_note_prefix;
mod trail_cleared_fields;
mod trail_cleared_note;
mod floor_recorded_reason;
mod append_arrival_demotion;
mod lax_repair;
mod backfill_lax;
mod mark_whole_floor_without_source;
mod synthetic_audit_actors;
mod synthetic_audit_verbs;
mod source_access_at;
mod derived_floor;
mod re_derived_floor;
mod estate_identity;

pub use backfill_accepted::backfill_accepted;
pub use verb::VERB;
pub use demotion_verb::DEMOTION_VERB;
pub use upgrade_actor::UPGRADE_ACTOR;
pub use inbound_actor::INBOUND_ACTOR;
pub(crate) use refusal_prefix::REFUSAL_PREFIX;
pub use state_field::STATE_FIELD;
pub use access_mask::ACCESS_MASK;
pub use sensitivity_tiers::SENSITIVITY_TIERS;
pub use trust_values::TRUST_VALUES;
pub use triggers::triggers;
pub use tightens::tightens;
pub use stricter::stricter;
pub use demoted::demoted;
pub use access_floor_slot::access_floor_slot;
pub use demotion_vocabulary::demotion_vocabulary;
pub use demotion_event::demotion_event;
use refusal_kind::refusal_kind;
pub use regraded::regraded;
pub use laxest_access::LAXEST_ACCESS;
pub use stricter_fields::stricter_fields;
pub use floor::floor;
pub use readable_floor::readable_floor;
pub use floor_held::floor_held;
pub use recording_floor::recording_floor;
pub use without_trust::without_trust;
pub use without_i22::without_i22;
pub use sensitivity_rank::sensitivity_rank;
pub use is_public::is_public;
pub use arrived::arrived;
pub use stored_access_agrees::stored_access_agrees;
pub use governed_columns::GOVERNED_COLUMNS;
pub use tunnel_governed_columns::TUNNEL_GOVERNED_COLUMNS;
pub use refuse_case_variant_columns::refuse_case_variant_columns;
pub use covers::covers;
pub use is_accepted::is_accepted;
pub(crate) use declared_state::declared_state;
#[doc(hidden)]
pub use bits::bits;
#[doc(hidden)]
pub use text::text;
pub use covered_facts::covered_facts;
pub use readable_adjective::readable_adjective;
pub use undeclared_access::undeclared_access;
pub use unfileable_access::unfileable_access;
pub use arrival_demotion::ArrivalDemotion;
pub use normalized_arrival::normalized_arrival;
pub use outcome::Outcome;
pub use demotion_reason::demotion_reason;
pub use apply::apply;
use source_row::source_row;
use fact_write::FactWrite;
#[doc(hidden)]
pub use fact_event::fact_event;
use write::write;
pub use floor_read_today_note::FLOOR_READ_TODAY_NOTE;
pub use trail_cleared_note_prefix::TRAIL_CLEARED_NOTE_PREFIX;
pub use trail_cleared_fields::trail_cleared_fields;
pub use trail_cleared_note::trail_cleared_note;
pub use floor_recorded_reason::floor_recorded_reason;
pub use append_arrival_demotion::append_arrival_demotion;
pub use lax_repair::LaxRepair;
pub use backfill_lax::backfill_lax;
use mark_whole_floor_without_source::mark_whole_floor_without_source;
pub use synthetic_audit_actors::SYNTHETIC_AUDIT_ACTORS;
pub use synthetic_audit_verbs::SYNTHETIC_AUDIT_VERBS;
pub use source_access_at::source_access_at;
use derived_floor::DerivedFloor;
use re_derived_floor::re_derived_floor;
pub use estate_identity::estate_identity;

#[cfg(test)]
mod test_support;
#[cfg(test)]
mod tests;
