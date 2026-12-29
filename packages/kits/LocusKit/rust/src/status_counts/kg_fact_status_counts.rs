/// The kg-fact counts of an estate status.
///
/// The count covers the facts `all_kg_facts()` returns: RowState raw currently
/// believed (declared Cluster A, raws 0-3) and passing derivation acceptance
/// (`filter_accepted_fact_derivations`). Facts with no derivation marker and
/// no binding are counted by COUNT alone; only bound or marked facts are read
/// to apply the acceptance check, which compares each one's source drawer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KGFactStatusCounts {
    /// Active facts that pass derivation acceptance, provisional or accepted.
    pub active: usize,
}
