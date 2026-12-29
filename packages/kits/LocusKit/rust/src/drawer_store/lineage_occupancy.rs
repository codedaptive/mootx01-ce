/// The answer to `DrawerStore::occupied_lineage_ids`: which of the asked
/// lineages the estate already carries, plus how many storage rows the lookup
/// read to decide. `rows_read` is the observable cost: it is bounded by the
/// rows carrying the asked lineages, never by estate size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineageOccupancy {
    /// The asked lineages carried by at least one drawer row of any kind.
    pub lineage_ids: std::collections::HashSet<uuid::Uuid>,
    /// Rows storage returned for the lookup, across all statements.
    pub rows_read: usize,
}
