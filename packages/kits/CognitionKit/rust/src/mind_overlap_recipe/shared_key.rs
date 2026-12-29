use locus_kit::drawer_fingerprint::uuid_text;

/// The shared key of two estates: both UUIDs in uppercase `uuid_text` form, the
/// lesser first, joined by `|`. It seeds the fingerprint families and the DP
/// noise, so its bytes are fixed (p2 ruling R-FP-CASE A).
pub(crate) fn shared_key(a: &uuid::Uuid, b: &uuid::Uuid) -> String {
    let (a, b) = (uuid_text(a), uuid_text(b));
    if a <= b { format!("{a}|{b}") } else { format!("{b}|{a}") }
}
