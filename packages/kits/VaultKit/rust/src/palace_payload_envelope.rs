//! palace_payload_envelope — the lossless encoding scheme for `NoteIR` fields
//! MemPalace's `add_drawer` cannot carry natively. The bytes are deterministic:
//! the same note always yields the same envelope.
//!
//! ## Why an envelope exists
//!
//! MemPalace's `mempalace_add_drawer` accepts exactly `wing`, `room`,
//! `content`, and the optional metadata `source_file` + `added_by`. A `NoteIR`
//! carries far more — frontmatter, wikilinks, an origin date, an attachment
//! ref, a substrate lineage UUID, KG facts, tags, a scope namespace, a kind
//! discriminator, the full path hierarchy, and the stable source key. The
//! pump's mandate is ZERO LOSS: whatever the target cannot accept as a native
//! argument is ENCODED into the payload so a re-import recovers it.
//!
//! ## The encoding (versioned, self-describing, recoverable)
//!
//! The drawer's stored `content` is:
//!
//! ```text
//! <verbatim note body>
//!
//! <!-- MOOT-ENVELOPE v1
//! { ...canonical JSON of the unmappable fields... }
//! MOOT-ENVELOPE -->
//! ```
//!
//! - The body above the marker is the note's verbatim `flattened_body`, so a
//!   MemPalace `search` (which embeds the whole content) still indexes the
//!   real prose and a human sees their note first.
//! - The marker is an HTML comment so Markdown viewers hide it; MemPalace
//!   stores content verbatim, so it survives byte-for-byte.
//! - The JSON is canonical (sorted keys, no slash escaping), so the same
//!   payload always yields the same bytes.
//! - `v1` is a format version; decode refuses a version it does not know.

mod decode;
mod decode_fields;
mod decoded;
mod decoded_fields;
mod encode;
mod encode_fields;
mod envelope_decode_error;
mod format_version;
mod markers;
mod palace_envelope_payload;
mod reconstruct_note;

pub use decode::decode;
pub use decode_fields::decode_fields;
pub use decoded::Decoded;
pub use decoded_fields::DecodedFields;
pub use encode::encode;
pub use encode_fields::encode_fields;
pub use envelope_decode_error::EnvelopeDecodeError;
pub use format_version::FORMAT_VERSION;
pub use palace_envelope_payload::PalaceEnvelopePayload;
pub use reconstruct_note::reconstruct_note;
