// door_index: the fixed door index of a door name.

/// Door index per door name, fixed for ever (RECALL-PLAN-01 § 8); 13 to 15
/// reserved.
pub fn door_index(door: &str) -> Option<usize> {
    const DOORS: [&str; 13] = [
        "memory_search", "recall_shaped", "recall_precise", "recall_temporal", "recall_walk",
        "recall_connected", "recall_distilled", "recall_vague", "recall_similar", "recall_scoped",
        "memory_recall_transcript", "synthesize", "recall_composed",
    ];
    DOORS.iter().position(|d| *d == door)
}
