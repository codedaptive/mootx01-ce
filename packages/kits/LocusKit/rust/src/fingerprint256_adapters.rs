//! LocusKit-specific marshaling adapters between i64 bitmap-coded
//! values and the substrate's canonical Fingerprint256 width.
//!
//! Routing convention. The substrate's math primitives live in
//! `substrate_types` at Fingerprint256 width (cookbook §1.2 P1-P12;
//! the 256-bit width is the substrate's canonical block layout). LocusKit stores per-row bitmaps as
//! i64 columns (adjective, operational, provenance). To route a
//! per-column bit operation through a substrate_types or substrate_kernel primitive —
//! XOR via `bitwise::difference`, OR via `or_reduce::reduce`, AND
//! via `bitwise::intersect`, popcount via `kernel` (substrate_kernel) — the column
//! packs into block 0 of a Fingerprint256 with blocks 1–3 reserved
//! zero.
//!
//! These adapters are NOT math primitives. They are type
//! conversions for the column-as-block-0 packing convention. The
//! math is owned by `substrate_types` and `substrate_kernel`; this module owns only the
//! carrier shape. No proof, no platform optimization, and no
//! conformance gate apply to a pack-and-unpack.
//!
//! Semantic note on block 0. Cookbook §3.2 assigns block 0 the
//! Bitmap-LSH SimHash output (a 64-bit signed projection over the
//! 192-bit row bitmap). When LocusKit packs a single i64 column
//! into block 0 for the purpose of routing a per-column bit op,
//! block 0 is being used as a generic 64-bit lane within the
//! carrier — NOT as a SimHash output. The math is correct (OR,
//! XOR, AND, popcount on 256 bits are well-defined for any
//! partition into blocks); only the SimHash-semantic
//! interpretation is contextual. Callers must not mix this
//! packing with code that reads block 0 as a Bitmap-LSH SimHash
//! output.

mod column_from_fingerprint;
mod fingerprint_from_column;
#[cfg(test)]
mod tests;

pub use self::column_from_fingerprint::column_from_fingerprint;
pub use self::fingerprint_from_column::fingerprint_from_column;
