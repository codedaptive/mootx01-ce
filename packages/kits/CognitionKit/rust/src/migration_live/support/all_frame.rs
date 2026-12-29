use locus_kit::filter::{Filter, HydrationLevel, Ordering, RecallFrame};

/// Recall all unconfirmed rows from an estate — used to inspect the parent
/// after a promotion.
pub(in crate::migration_live) fn all_frame() -> RecallFrame {
    let mut f = RecallFrame::new(vec![Filter::Unconfirmed]);
    f.hydration_level = HydrationLevel::Structured;
    f.ordering = Ordering::ByEventTimeDesc;
    f
}
