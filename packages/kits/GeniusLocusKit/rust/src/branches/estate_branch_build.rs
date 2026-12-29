// estate_branch_build.rs — EstateBranch construction: the fresh in-memory branch
// estate and `build`, which copies the snapshot rows into it.

use std::collections::BTreeSet;
use std::sync::Arc;

use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::OwnerCredentials;
use uuid::Uuid;

use super::{BranchError, BranchId, BranchStatus, EstateBranch};

impl EstateBranch {
    /// Build a fresh, isolated in-memory branch estate (owner encodes the
    /// branch id as `branch-<uuid>`). InMemoryDrawerStore allocates its own
    /// InMemoryStorage; backend identity is at the type.
    pub(super) fn new_branch_estate(branch_id: BranchId, now: i64) -> Result<Estate, BranchError> {
        let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(now, None)?);
        // GLK's acceptance source over the branch's own storage (R-305).
        if let Some(storage) = store.storage() {
            store.install_fact_derivation_acceptance_source(Some(Arc::new(
                crate::glk_fact_derivation_acceptance_source::GlkFactDerivationAcceptanceSource::new(storage))));
        }
        let owner = OwnerCredentials::new(format!("branch-{branch_id}"));
        Ok(Estate::create(store, owner, None)?)
    }

    /// Copy `snapshot_rows` into a new branch estate, recording the minted
    /// branch-estate IDs as the derivation snapshot. Shared by both derive
    /// entry points. `pub(crate)` — branches are minted through the
    /// coordinator's verbs.
    pub(crate) fn build(
        name: String,
        parent_estate: Estate,
        snapshot_rows: &[Drawer],
        lineage_depth: usize,
        now: i64,
        node_store: Option<&Arc<locus_kit::node_store::NodeStore>>,
    ) -> Result<Self, BranchError> {
        let branch_id = Uuid::new_v4();
        let branch_estate = Self::new_branch_estate(branch_id, now)?;
        let mut snapshot_ids = BTreeSet::new();
        for row in snapshot_rows {
            let (wing, room) = Self::resolve_node_names(node_store, row);
            let stored = branch_estate.capture(
                Self::capture_frame_from(row, wing.as_deref(), &room),
                now,
            )?;
            snapshot_ids.insert(stored.id);
        }
        Ok(EstateBranch {
            branch_id,
            name,
            lineage_depth,
            branch_estate,
            parent_estate,
            snapshot_ids,
            status: BranchStatus::Active,
            disqualification_reason: None,
        })
    }
}
