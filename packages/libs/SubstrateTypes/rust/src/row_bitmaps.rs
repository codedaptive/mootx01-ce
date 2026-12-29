// Row-level adjective/operational/provenance bitmap layout, made
// explicit as a value type.
//
// Storage is three i64 columns: 192 bits per row (cookbook §2.1).
// Each holds named bit-fields at specific positions (§2.3 / §2.4 / §2.5).
// BitVector216 is the abstract 36-field × 6-bit presence grid used for
// MatrixF indexing. RowBitmaps carries only part of that grid (SPEC I-3):
//
//     adjective    fields  0..<12  → adjective_bitmap   (bits 0–27 used)
//     operational  fields 12..<24  → operational_bitmap (bits 0–27 used)
//     provenance   fields 24..<36  → provenance_bitmap  (bits 0–41 used)
//
// The named fields occupy specific ranges, not a uniform 12 × 6-bit grid.
// RowBitmaps::field(idx) reads six-bit slices of each i64: only four bits
// of fields 10, 22 and 34 fit, and fields 11, 23 and 35 are absent (SPEC I-3).
// The named row fields use only bits 0–27/0–27/0–41. For the full abstract
// 216-bit grid, use BitVector216::from_presence_bytes directly.

mod row_bitmaps;
mod row_bitmaps_impl;

// ---------------------------------------------------------------------------

mod bit_vector216;
mod bit_vector216_impl;

pub use bit_vector216::BitVector216;
pub use row_bitmaps::RowBitmaps;

#[cfg(test)]
mod tests;
