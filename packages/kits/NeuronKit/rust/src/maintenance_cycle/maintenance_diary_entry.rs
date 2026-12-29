// maintenance_cycle/maintenance_diary_entry.rs
//
// The `MaintenanceDiaryEntry` struct.

/// The one diary entry a cycle writes (step 6); its summary text is pinned by tests.
#[derive(Clone, Debug, PartialEq)]
pub struct MaintenanceDiaryEntry {
    pub agent_name: String,
    pub entry: String,
    pub topic: String,
    pub wing: String,
    pub room: String,
}
