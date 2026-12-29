use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    /// All kg-facts in the estate that are in the declared Cluster-A
    /// (active) set, raws 0-3, ordered by `filed_at` ascending. Estate-level pass-through
    /// over `DrawerStore::all_kg_facts`.
    pub fn all_kg_facts(&self) -> Result<Vec<crate::kg_fact::KGFact>, LocusKitError> {
        self.store.all_kg_facts()
    }

    /// The active kg-facts anchored to `source_drawer_id`, ordered by
    /// `filed_at` ascending, by one indexed read of that drawer's facts.
    /// Estate-level pass-through over `DrawerStore::kg_facts_for_drawer`;
    /// the resumable JSON import reads it to find the facts an earlier run
    /// already filed.
    pub fn kg_facts_for_drawer(
        &self,
        source_drawer_id: &str,
    ) -> Result<Vec<crate::kg_fact::KGFact>, LocusKitError> {
        self.store.kg_facts_for_drawer(source_drawer_id)
    }

    /// All kg-facts in the estate regardless of lifecycle state — active AND
    /// retired — ordered by `filed_at` ascending. Estate-level pass-through
    /// over `DrawerStore::all_kg_facts_including_retired`.
    pub fn all_kg_facts_including_retired(&self) -> Result<Vec<crate::kg_fact::KGFact>, LocusKitError> {
        self.store.all_kg_facts_including_retired()
    }

    /// Insert a kg-fact into the estate. Estate-level pass-through over
    /// `DrawerStore::add_kg_fact`. GLK calls this rather than the store, because
    /// `estate.store` is `pub(crate)` and not reachable from `GeniusLocusKit` (B-1 compliance).
    pub fn add_kg_fact(&self, fact: &crate::kg_fact::KGFact) -> Result<(), LocusKitError> {
        self.store.add_kg_fact(fact)
    }

    /// Retire a kg-fact by transitioning its state to `Withdrawn` and writing a
    /// sealed audit row. Estate-level pass-through over
    /// `DrawerStore::withdraw_kg_fact`. `changed_by` names the actor;
    /// `reason` is optional human-readable context. GLK calls this rather than
    /// the store.
    pub fn withdraw_kg_fact(
        &self,
        id: &str,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.store.withdraw_kg_fact(id, changed_by, reason, now)
    }

    /// Accept a provisional kg-fact (contract 2.0.0 C17): clear its
    /// provisional bit with a sealed audit row. Estate-level pass-through over
    /// `DrawerStore::accept_kg_fact`, for GLK (B-1 compliance).
    pub fn accept_kg_fact(&self, id: &str, changed_by: &str, now: i64) -> Result<(), LocusKitError> {
        self.store.accept_kg_fact(id, changed_by, now)
    }

    /// One kg-fact by id, or `None`. Estate-level pass-through over
    /// `DrawerStore::get_kg_fact`, for GLK (B-1 compliance).
    pub fn get_kg_fact(&self, id: &str) -> Result<Option<crate::kg_fact::KGFact>, LocusKitError> {
        self.store.get_kg_fact(id)
    }
}
