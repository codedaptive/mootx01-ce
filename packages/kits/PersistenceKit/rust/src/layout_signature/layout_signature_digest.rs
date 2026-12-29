//! layout_signature_digest: the FNV-1a 64 digest of the layout signature text.

use super::{fnv1a64_fold, layout_signature_text, FNV1A64_OFFSET_BASIS};
use crate::schema::SchemaDeclaration;

/// FNV-1a 64 digest of [`layout_signature_text`], lowercase hex.
///
/// A compact fingerprint for logs and quick comparison. NOT a cryptographic
/// attestation — parity gates should compare the full signature text.
pub fn layout_signature_digest(schema: &SchemaDeclaration) -> String {
    let text = layout_signature_text(schema);
    format!(
        "{:016x}",
        fnv1a64_fold(text.as_bytes(), FNV1A64_OFFSET_BASIS)
    )
}
