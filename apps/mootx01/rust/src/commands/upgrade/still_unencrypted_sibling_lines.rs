/// The `Also STILL UNENCRYPTED` lines for the swap's sidelined `-wal` and
/// `-shm` siblings, one per sibling, in the order the swap reported them.
///
/// Each line names the sibling's untrashed path when the trash seam left the
/// file in place, and its trashed location when the seam moved it. A sibling
/// with neither path set has nowhere to point, so it yields no line. The
/// Swift port's `stillUnencryptedSiblingLines` renders the same text.
pub(super) fn still_unencrypted_sibling_lines(
    siblings: &[persistence_kit::estate_migration::SiblingOutcome],
) -> Vec<String> {
    siblings
        .iter()
        .filter_map(|sibling| {
            let path = sibling
                .untrashed_path
                .clone()
                .or_else(|| sibling.trashed_url.as_ref().map(|p| p.display().to_string()))?;
            Some(format!("    Also STILL UNENCRYPTED: {path}"))
        })
        .collect()
}
