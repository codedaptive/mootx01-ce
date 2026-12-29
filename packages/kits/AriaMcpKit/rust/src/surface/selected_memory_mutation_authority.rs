/// Selected-v2 mutation admission stays bound to the single public estate
/// and to the caller binding the entry point chose for this one operation
/// (a caller named by the server identity on the public lane, the user or the
/// provider name on the manager lane). The lower service revalidates
/// both after every write before the surface can claim a completed result.
/// The sensitivity ceiling is carried so that write paths gate identically to
/// the read path — a caller holding only a UUID cannot mutate a row it cannot
/// read.
pub(super) struct SelectedMemoryMutationAuthority<'a> {
    pub(super) registry: &'a crate::estate_registry::EstateRegistry,
    pub(super) caller_binding: &'a crate::v2::caller_binding::V2CallerBinding,
    pub(super) now_millis: i64,
    pub(super) maximum_sensitivity: locus_kit::adjectives::AdjectiveSensitivity,
}
