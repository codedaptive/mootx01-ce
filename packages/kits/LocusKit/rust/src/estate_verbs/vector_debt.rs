use crate::drawer::Drawer;
use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    /// The span-encode duty's work items (active, non-empty, bit 27 clear),
    /// ordered by id, paged by `after_drawer_id`. Pass-through over
    /// `DrawerStore::span_index_debt_batch`.
    pub fn span_index_debt_batch(
        &self,
        limit: usize,
        after_drawer_id: Option<&str>,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        self.store.span_index_debt_batch(limit, after_drawer_id)
    }

    /// Count of drawers still awaiting span encoding — the span-encode
    /// drain's `pending`. Pass-through over
    /// `DrawerStore::count_span_index_debt`.
    pub fn count_span_index_debt(&self) -> Result<usize, LocusKitError> {
        self.store.count_span_index_debt()
    }

    /// Set or clear kg-fact bit 14 (`FACT_VECTORS_INDEXED_FLAG`) on one
    /// fact. Pass-through over `DrawerStore::set_fact_vectors_indexed`.
    pub fn set_fact_vectors_indexed(&self, fact_id: &str, indexed: bool) -> Result<usize, LocusKitError> {
        self.store.set_fact_vectors_indexed(fact_id, indexed)
    }

    /// The span-encode duty's fact work items (active, bit 14 clear), oldest
    /// id first, paged by `after_fact_id`. Pass-through over
    /// `DrawerStore::fact_vector_debt_batch`.
    pub fn fact_vector_debt_batch(
        &self,
        limit: usize,
        after_fact_id: Option<&str>,
    ) -> Result<Vec<crate::kg_fact::KGFact>, LocusKitError> {
        self.store.fact_vector_debt_batch(limit, after_fact_id)
    }

    /// Count of active facts still owed their two span vectors: the
    /// `facts.vectors` drain's `pending`. Pass-through over
    /// `DrawerStore::count_fact_vector_debt`.
    pub fn count_fact_vector_debt(&self) -> Result<usize, LocusKitError> {
        self.store.count_fact_vector_debt()
    }

    /// Ids of retired facts whose span vectors are still to be deleted (bit 14 set),
    /// oldest id first, paged by `after_fact_id`.
    /// Pass-through over `DrawerStore::retired_fact_vector_holders`.
    pub fn retired_fact_vector_holders(&self, limit: usize, after_fact_id: Option<&str>) -> Result<Vec<String>, LocusKitError> {
        self.store.retired_fact_vector_holders(limit, after_fact_id)
    }

    /// Count of retired facts whose span vectors are still to be deleted.
    /// Pass-through over `DrawerStore::count_retired_fact_vector_holders`.
    pub fn count_retired_fact_vector_holders(&self) -> Result<usize, LocusKitError> {
        self.store.count_retired_fact_vector_holders()
    }
}
