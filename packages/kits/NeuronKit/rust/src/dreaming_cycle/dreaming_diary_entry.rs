// dreaming_cycle/dreaming_diary_entry.rs
//
// The `DreamingDiaryEntry` struct.

/// The one diary entry a cycle writes (step 7). The `entry` text is the
/// integer-only cycle summary (byte-stable format).
#[derive(Clone, Debug, PartialEq)]
pub struct DreamingDiaryEntry {
    pub agent_name: String,
    pub entry: String,
    pub topic: String,
    pub wing: String,
    pub room: String,
}
