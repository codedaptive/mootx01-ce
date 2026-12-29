// partial_recall/block_structure.rs
//
// The `BLOCK_STRUCTURE` constant.

/// Block index of each fingerprint family (layout in
/// GENIUSLOCUS_ENGINEERING_COOKBOOK §3.1). Callers build the `HashSet<u8>`
/// block sets passed to `partial_recall` from these. Block 0 is Bitmap-LSH,
/// though the code names it `BLOCK_STRUCTURE`.
pub const BLOCK_STRUCTURE: u8 = 0;
