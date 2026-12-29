// Where a resumed `drawerIndexRebuilt` step continues in its training-ordered list.

/// Where a resumed `drawerIndexRebuilt` step continues in `ids`, the
/// training-ordered list the step walks (`active_content_ids`: filed_at,
/// content bytes, id with ASCII case folded, then id bytes).
///
/// The checkpoint cursor is the last id of the last committed batch of that
/// same list, so the walk continues right after the cursor's position. The
/// cursor is found by byte equality: equal under the list's id order (fold,
/// then bytes) means byte-equal, and an id spelled in the other case is a
/// different stored id. Searching for "the first id greater than the
/// cursor" would be wrong here: the list is not in id order, so that search
/// skips or repeats ids.
///
/// Returns `Some(0)` for `None` (no checkpoint yet), and `None` when the
/// cursor is not in the list (its Drawer was retired or emptied between the
/// interruption and the resume, or the list is empty): the caller then walks
/// the whole list.
pub(super) fn rebuild_resume_index(ids: &[String], cursor: Option<&str>) -> Option<usize> {
    let Some(cursor) = cursor else { return Some(0) };
    ids.iter()
        .position(|id| id.as_bytes() == cursor.as_bytes())
        .map(|position| position + 1)
}

#[cfg(test)]
mod rebuild_resume_tests;
