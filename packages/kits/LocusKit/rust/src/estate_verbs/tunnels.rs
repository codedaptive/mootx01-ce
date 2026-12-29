use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::tunnel::Tunnel;

impl Estate {
    // -----------------------------------------------------------------------
    // tunnels_from_wing
    // -----------------------------------------------------------------------

    /// Read the tunnels originating in `wing` — the estate-level surface over
    /// `DrawerStore::tunnels_from_wing`. The drawer-to-drawer tunnels are the
    /// edges of the estate's association graph; a reasoning lens (e.g.
    /// keystone centrality) consumes them through the kit. Read-only.
    ///
    /// Sensitivity gate: the underlying store query filters only by source
    /// wing + tombstone, so it would return restricted/secret tunnel edges
    /// (endpoint ids, free-form labels, adjective bitmaps) that the drawer
    /// recall pipeline excludes by default. This surface applies the same
    /// no-claims sensitivity ceiling that BitmapEvaluator inserts for drawers:
    /// Normal tier (normal + elevated) visible, restricted and secret excluded.
    /// A reasoning lens reading the graph therefore never sees an edge whose tier
    /// is above the default recall ceiling. Trust and state axes are not gated
    /// here (sensitivity is the disclosure-relevant axis; the drawer endpoints are
    /// independently sensitivity-gated on recall). Synthetic containment edges
    /// carry adjective_bitmap 0 (Normal) and always pass. The gate is applied here, at
    /// the source, so every caller of `tunnels_from_wing` is covered.
    pub fn tunnels_from_wing(&self, wing: &str) -> Result<Vec<Tunnel>, LocusKitError> {
        self.tunnels_from_wing_with_ceiling(wing, false)
    }

    /// `including_restricted` is the ONE sanctioned widening of the tunnel
    /// sensitivity gate: the vault export's `believed-including-private`
    /// scope — the owner's explicit opt-in for Private-tier bulk export
    /// — must carry provenance tunnels to restricted
    /// drawers, mirroring the drawer-side tier rule
    /// (`VaultExportScope::includes_private_tier`). Secret-tier edges are
    /// excluded UNCONDITIONALLY — no parameter widens past restricted,
    /// matching the drawer side where secret never bulk-exports.
    pub fn tunnels_from_wing_with_ceiling(
        &self,
        wing: &str,
        including_restricted: bool,
    ) -> Result<Vec<Tunnel>, LocusKitError> {
        use crate::adjectives::AdjectiveSensitivity;
        Ok(self
            .store
            .tunnels_from_wing(wing)?
            .into_iter()
            .filter(|t| match t.adjective_sensitivity() {
                AdjectiveSensitivity::Normal | AdjectiveSensitivity::Elevated => true,
                AdjectiveSensitivity::Restricted => including_restricted,
                AdjectiveSensitivity::Secret => false,
            })
            .collect())
    }

    /// Add a tunnel (an association-graph edge) to the estate — the
    /// estate-level surface over `DrawerStore::add_tunnel`. The reasoning
    /// graph the keystone lens consumes is built from these.
    pub fn add_tunnel(&self, tunnel: &Tunnel) -> Result<(), LocusKitError> {
        self.store.add_tunnel(tunnel)
    }

    /// Insert a tunnel with its capture audit event atomically (LOCUSKIT_SPEC I-8),
    /// returning the stored endpoint-stamped tunnel. Raw `add_tunnel` is unchanged.
    pub fn add_tunnel_audited(&self, tunnel: &Tunnel, changed_by: &str, now: i64) -> Result<Tunnel, LocusKitError> {
        self.store.add_tunnel_audited(tunnel, changed_by, now)
    }

    /// All tunnels in the estate across all wings. Estate-level pass-through
    /// over `DrawerStore::all_tunnels`. Used by GLK to expose the full
    /// association graph the dreaming reader needs (B-1 compliance).
    pub fn all_tunnels(&self) -> Result<Vec<crate::tunnel::Tunnel>, LocusKitError> {
        self.store.all_tunnels()
    }

    /// Fetch one tunnel by id (`None` when absent). Read-only estate-level
    /// pass-through over `DrawerStore::get_tunnel`. The GLK review-ladder
    /// verbs (endorse/object) read the current bitmap and ext ledger through
    /// this before stamping.
    pub fn get_tunnel(&self, id: &str) -> Result<Option<crate::tunnel::Tunnel>, LocusKitError> {
        self.store.get_tunnel(id)
    }

    /// All non-tombstoned, non-retired tunnels estate-wide.
    ///
    /// Active-edge view: retired tunnels (bit 13 of `operational_bitmap` set) are
    /// excluded, so retiring a tunnel removes it from the dreaming suppression set
    /// and a later co-recall can re-propose it.
    /// Full history remains available via `all_tunnels()`.
    pub fn all_active_tunnels(&self) -> Result<Vec<crate::tunnel::Tunnel>, LocusKitError> {
        self.store.all_active_tunnels()
    }

    /// Active tunnels from every source in `source_ids`, in `filed_at` order,
    /// in one read. Delegates to `DrawerStore::active_tunnels_from_sources`.
    pub fn active_tunnels_from_sources(
        &self,
        source_ids: &[String],
    ) -> Result<Vec<crate::tunnel::Tunnel>, LocusKitError> {
        self.store.active_tunnels_from_sources(source_ids)
    }

    /// Active tunnels of any kind in `kinds` touching any drawer in
    /// `drawer_ids` on the side `direction` names, in `filed_at` then id
    /// order, in one batched read. Ids compare case-insensitively: either
    /// UUID spelling reaches the tunnels the estate stored in the other.
    /// Delegates to `DrawerStore::active_tunnels_touching`.
    pub fn active_tunnels_touching(
        &self,
        kinds: &[crate::tunnel_operational::TunnelKind],
        drawer_ids: &[String],
        direction: crate::tunnel::TunnelReadDirection,
    ) -> Result<Vec<crate::tunnel::Tunnel>, LocusKitError> {
        self.store.active_tunnels_touching(kinds, drawer_ids, direction)
    }
}
