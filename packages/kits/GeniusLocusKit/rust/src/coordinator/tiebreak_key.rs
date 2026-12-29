//! `tiebreak_key`: Deterministic sort key for a fusion tiebreak.

// MARK: - Fusion tiebreak helper

/// Deterministic sort key for a fusion tiebreak.
///
/// Drawer `content` is EMPTY on the recall path: `RecallFrame` defaults to
/// `HydrationLevel::Structured`, which reads no blobs.
///
/// Treat an empty key as absent and fall back to the id. Content still wins
/// wherever it IS populated (replay determinism across imports); the id is
/// unique, so the comparator is a total order either way.
#[inline]
pub(crate) fn tiebreak_key<'a>(content: Option<&'a str>, id: &'a str) -> &'a str {
    match content {
        Some(c) if !c.is_empty() => c,
        _ => id,
    }
}
