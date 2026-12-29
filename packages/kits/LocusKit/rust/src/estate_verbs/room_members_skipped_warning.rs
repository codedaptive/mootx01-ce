pub(crate) fn room_members_skipped_warning(skipped: usize) -> Option<String> {
    (skipped > 0).then(|| {
        format!("[locus_kit] WARNING: room_members skipped {skipped} undecodable drawer rows")
    })
}
