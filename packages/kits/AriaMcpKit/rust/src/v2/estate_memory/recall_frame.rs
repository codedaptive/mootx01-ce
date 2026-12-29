use locus_kit::filter::{Filter, HydrationLevel, RecallFrame};

use crate::v2::core_memory::V2MemoryOperationContext;

use super::sensitivity::sensitivity;

pub(super) fn recall_frame(context: &V2MemoryOperationContext, limit: usize) -> RecallFrame {
    let filters = context.sensitivity_ceiling.map(|value| vec![Filter::SensitivityAtMost(sensitivity(value))]).unwrap_or_default();
    let mut frame = RecallFrame::new(filters);
    frame.hydration_level = HydrationLevel::Full;
    frame.limit = Some(limit);
    frame
}
