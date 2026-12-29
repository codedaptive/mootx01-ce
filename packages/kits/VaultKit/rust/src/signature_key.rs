/// One dedup key built from ordered parts: each part as its UTF-8 byte length in
/// decimal, a colon, then the part's text, concatenated with no separator.
///
/// The lengths fix where each part ends, so no character inside a part can move
/// a boundary: two keys are equal only when every part is byte-equal. Swift's
/// `signatureKey` builds the identical bytes, so both ports agree on what
/// counts as a duplicate.
///
/// Callers: `DrawerMapping::tunnel_signature` and the palace bridge's
/// `kg_triple_signature`.
pub(crate) fn signature_key(parts: &[&str]) -> String {
    parts.iter().map(|part| format!("{}:{part}", part.len())).collect()
}

#[cfg(test)]
#[path = "signature_key_tests.rs"]
mod tests;
