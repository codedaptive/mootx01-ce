/// One row's adjective, operational and provenance bitmaps as three
/// i64 columns (192 bits, cookbook §2.1). These carry part of the abstract
/// BitVector216 grid (SPEC I-3).
///
/// Fields within each column:
///   `adjective`    — 36-field grid columns 0–11  (bits 0–27 used)
///   `operational`  — 36-field grid columns 12–23 (bits 0–27 used)
///   `provenance`   — 36-field grid columns 24–35 (bits 0–41 used)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct RowBitmaps {
    /// Adjective column: fields 0..12 of the grid.
    pub adjective:   i64,
    /// Operational column: fields 12..24 of the grid.
    pub operational: i64,
    /// Provenance column: fields 24..36 of the grid.
    pub provenance:  i64,
}
