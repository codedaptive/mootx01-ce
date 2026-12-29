use super::{DiaryActorClass, DiaryBatchMembership, DiaryEventClass, DiarySeverity};
use crate::diary_entry::DiaryEntry;
use substrate_kernel::bit_field;

impl DiaryEntry {
    /// Decode bits 0–3 of `operational_bitmap` as a `DiaryEventClass`.
    pub fn event_class(&self) -> DiaryEventClass {
        DiaryEventClass::from_raw(bit_field::extract_field(self.operational_bitmap, 0, 4))
    }

    /// Decode bits 4–6 of `operational_bitmap` as a `DiarySeverity`.
    /// Returns `Trace` for the intentionally-gapped scale raws (1, 3,
    /// 5, 7).
    pub fn severity(&self) -> DiarySeverity {
        DiarySeverity::from_raw(bit_field::extract_field(self.operational_bitmap, 4, 3))
    }

    /// Decode bits 7–9 of `operational_bitmap` as a `DiaryActorClass`.
    pub fn actor_class(&self) -> DiaryActorClass {
        DiaryActorClass::from_raw(bit_field::extract_field(self.operational_bitmap, 7, 3))
    }

    /// Decode bits 10–12 of `operational_bitmap` as a
    /// `DiaryBatchMembership`.
    pub fn batch_membership(&self) -> DiaryBatchMembership {
        DiaryBatchMembership::from_raw(bit_field::extract_field(self.operational_bitmap, 10, 3))
    }

    /// Decode bit 13 of `operational_bitmap`. True when this entry
    /// requires a follow-up action.
    pub fn requires_followup(&self) -> bool {
        bit_field::extract_flag(self.operational_bitmap, 13)
    }
}
