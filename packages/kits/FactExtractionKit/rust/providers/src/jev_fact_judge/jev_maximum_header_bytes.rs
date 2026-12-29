//! The cap on a Jev response's headers.
/// The response header cap: 16 KiB, read before the body.
pub const JEV_MAXIMUM_HEADER_BYTES: usize = 16_384;
