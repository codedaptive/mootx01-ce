// Data only; Tally::add is in tally_add.rs, tested by tally_add_tests.rs.

/// One container's live drawers, and how many of them are bulk-exportable.
/// Both counts come from the same rows (S-517 item 1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(in crate::coordinator) struct Tally {
    pub live: usize,
    pub visible: usize,
}
