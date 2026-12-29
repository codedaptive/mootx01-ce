//! DiaryEntry operational value types.
//!
//! Per `docs/specs/GENIUSLOCUS_ARCHITECTURE_SPEC_v0.35.md` § 5.6.
//!
//! Four typed axes describe a diary entry's event semantics and
//! operational state, packed into the per-row `operational_bitmap`
//! Int64 column.
//!
//! ## Diary operational layout (low-to-high)
//!
//! ```text
//! bits 0–3   DiaryEventClass      (4 bits, contiguous, 12 cases)
//! bits 4–6   DiarySeverity        (3 bits, scale-gapped, 0/2/4/6)
//! bits 7–9   DiaryActorClass      (3 bits, contiguous, 5 cases)
//! bits 10–12 DiaryBatchMembership (3 bits, contiguous, 4 cases)
//! bit  13    requires_followup    (1 bit, exclusive)
//! bits 14–63 reserved
//! ```

mod diary_actor_class;
mod diary_actor_class_raw;
mod diary_batch_membership;
mod diary_batch_membership_raw;
mod diary_entry_accessors;
mod diary_event_class;
mod diary_event_class_raw;
mod diary_severity;
mod diary_severity_ord;
mod diary_severity_partial_ord;
mod diary_severity_raw;
#[cfg(test)]
mod tests;

pub use self::diary_actor_class::DiaryActorClass;
pub use self::diary_batch_membership::DiaryBatchMembership;
pub use self::diary_event_class::DiaryEventClass;
pub use self::diary_severity::DiarySeverity;
