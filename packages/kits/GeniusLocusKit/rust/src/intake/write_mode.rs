// intake/write_mode.rs — the execution mode of a write verb (regular or
// impatient) and its wire spelling.

/// The execution mode for a write verb (D-A).
///
/// `Regular` is the default: the write returns as soon as the drawer row lands,
/// and semantic encoding happens asynchronously on the Corpus's drain worker.
/// `Impatient` trades write latency for immediate searchability: the drawer is
/// ingested into the Corpus inline before the write returns.
///
/// The raw-value strings (`"regular"` / `"impatient"`) are the stable wire
/// spellings.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriteMode {
    /// Enqueue the drawer onto the Corpus ingest queue; the drain worker encodes
    /// it asynchronously.
    Regular,
    /// Encode inline before the write returns; immediately searchable.
    Impatient,
}

impl WriteMode {
    /// The stable wire spelling of the mode.
    pub fn raw_value(self) -> &'static str {
        match self {
            WriteMode::Regular => "regular",
            WriteMode::Impatient => "impatient",
        }
    }
}
