/// The MemPalace `add_drawer` arguments for one note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PalaceDrawerArgs {
    /// The `wing` argument — the project/top-level grouping.
    pub wing: String,
    /// The `room` argument — the aspect/sub-grouping.
    pub room: String,
    /// The `content` argument — verbatim body plus the fenced envelope.
    pub content: String,
    /// The `source_file` metadata argument — the note's stable source key.
    pub source_file: String,
    /// The `added_by` metadata argument — the pump actor id.
    pub added_by: String,
}
