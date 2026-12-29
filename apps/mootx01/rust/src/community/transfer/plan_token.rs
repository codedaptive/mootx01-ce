//! `extract_plan_uuid` and `extract_plan_fingerprint`: the two halves of a
//! plan token `"<uuid>:<fingerprint>"`. One file for the pair: each is the
//! other's complement over the same split.

/// The token split as Swift's `split(separator: ":", maxSplits: 1)`, which
/// omits empty pieces: leading colons are skipped, the split is at the next
/// colon, and both halves must be non-empty.
fn split(token: &str) -> Option<(&str, &str)> {
    let (uuid, fingerprint) = token.trim_start_matches(':').split_once(':')?;
    (!fingerprint.is_empty()).then_some((uuid, fingerprint))
}

/// The plan's key, or `None` when the token has no two halves.
pub(super) fn extract_plan_uuid(token: &str) -> Option<&str> {
    split(token).map(|(uuid, _)| uuid)
}

/// The estate fingerprint at plan time, or `""` when the token has no two
/// halves.
pub(super) fn extract_plan_fingerprint(token: &str) -> &str {
    split(token).map_or("", |(_, fingerprint)| fingerprint)
}

#[cfg(test)] #[path = "plan_token_tests.rs"] mod tests;
