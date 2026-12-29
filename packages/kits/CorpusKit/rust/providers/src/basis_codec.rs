//! Shared little-endian binary codec for distributional-provider basis serialization.
//! One definition, used by both stateful providers (RandomIndexing and
//! LSA). This is PROVIDER-FORMAT code, not a math primitive —
//! it lives in `corpus-kit-providers`, never in the substrate.
//!
//! ## Why a hand-rolled binary codec rather than serde/JSON
//!
//! The format is the CROSS-PORT CONTRACT: identical trained state on Swift
//! and Rust MUST produce byte-identical blobs. JSON float encoding, key
//! ordering, and whitespace are not guaranteed identical across the two
//! language ecosystems. A fixed little-endian binary layout with explicit
//! sorted-key map ordering removes every source of ambiguity: the byte
//! stream is a pure function of the logical state.
//!
//! ## Byte format (the cross-port contract)
//!
//!   - Endianness: LITTLE-ENDIAN throughout, no exceptions.
//!   - Integers: u32 → 4 bytes LE; u64 → 8 bytes LE.
//!   - Float32:  IEEE-754 bit pattern (`f32::to_bits` / `to_le_bytes`).
//!   - String:   u32 LE byte-length prefix, then that many UTF-8 bytes.
//!   - `Vec<f32>`: u32 LE element count, then count × (f32 = 4 bytes).
//!   - `Vec<Vec<f32>>` (matrix): u32 LE row count, then each row as a vec.
//!   - Map<String,*> (values: `Vec<f32>`, u32, or f32): u32 LE entry count,
//!     then entries emitted in
//!     LEXICOGRAPHICALLY ASCENDING order of the key's UTF-8 bytes. Rust's
//!     `Ord for str` compares by bytes; the Swift port sorts by the same
//!     UTF-8 byte order, so both ports emit identical bytes for a given map.
//!
//! Each provider blob is framed as:
//!   MAGIC (4 ASCII bytes, provider-specific) | FORMAT_VERSION (1 byte) | payload
//!
//! The magic + version live at the FRONT so a reader can detect and
//! version a persisted basis without parsing the payload. An unknown
//! version or a truncated blob is rejected with a structured
//! `BasisCodecError` — never a panic or out-of-bounds unwrap.

mod basis_codec_error;
mod basis_codec_error_display;
mod basis_format_version;
mod basis_reader;
mod basis_writer;

pub use basis_codec_error::BasisCodecError;
pub use basis_format_version::BASIS_FORMAT_VERSION;
pub use basis_reader::BasisReader;
pub use basis_writer::BasisWriter;

// MARK: - Unit tests (primitive round-trips)

#[cfg(test)]
mod tests;
