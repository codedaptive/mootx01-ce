use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    /// All non-tombstoned diary entries in the estate, ordered by `filed_at`
    /// ascending. Estate-level pass-through over `DrawerStore::all_diary_entries`.
    pub fn all_diary_entries(&self) -> Result<Vec<crate::diary_entry::DiaryEntry>, LocusKitError> {
        self.store.all_diary_entries()
    }

    /// Insert a diary entry into the estate. Estate-level pass-through over
    /// `DrawerStore::add_diary_entry`. GLK calls this rather than the store (B-1 compliance).
    pub fn add_diary_entry(
        &self,
        entry: &crate::diary_entry::DiaryEntry,
    ) -> Result<(), LocusKitError> {
        self.store.add_diary_entry(entry)
    }

    /// Most-recent `last_n` non-tombstoned diary entries for `agent_name`,
    /// newest first. Estate-level pass-through over `DrawerStore::read_diary`.
    /// GLK calls this rather than the store (B-1 compliance).
    pub fn read_diary(
        &self,
        agent_name: &str,
        last_n: usize,
    ) -> Result<Vec<crate::diary_entry::DiaryEntry>, LocusKitError> {
        self.store.read_diary(agent_name, last_n)
    }
}
