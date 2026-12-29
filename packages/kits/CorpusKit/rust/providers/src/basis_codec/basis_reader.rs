mod collections;
mod scalars;

// MARK: - Reader

/// Sequential little-endian byte reader for basis deserialization.
///
/// Every read advances a cursor and bounds-checks against the buffer. A
/// read past the end returns `Err(BasisCodecError::Truncated)` — there is
/// NO unwrap and NO out-of-bounds panic on a truncated blob.
pub struct BasisReader<'a> {
    bytes: &'a [u8],
    cursor: usize,
}
