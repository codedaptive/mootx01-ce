use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::tunnel::Tunnel;

impl Estate {
    /// Persist a review-ladder state change (operational bitmap + ext
    /// review ledger) in one update. Estate-level surface over
    /// `DrawerStore::stamp_tunnel_review` — the write primitive behind
    /// the GLK endorsement verbs. LocusKit owns the column; GLK owns the
    /// review policy. Returns `TunnelNotFound` when the tunnel does not
    /// exist, or `TunnelNoLongerProposed` when the tunnel has left
    /// `Proposed` lifecycle since the caller's last read (an optimistic-concurrency guard).
    pub fn stamp_tunnel_review(
        &self,
        tunnel_id: &str,
        operational_bitmap: i64,
        ext: Option<&str>,
    ) -> Result<(), LocusKitError> {
        self.store.stamp_tunnel_review(tunnel_id, operational_bitmap, ext)
    }

    /// Flip bit 13 of `operational_bitmap` to retire a tunnel.
    ///
    /// Throws `TunnelNotFound` if no non-tombstoned tunnel with `tunnel_id` exists.
    /// The caller (NeuronKit via the GLK seam) is responsible for writing a diary
    /// entry recording the retirement decision; this method performs only the
    /// bitmap update (B-1 compliant).
    pub fn retire_tunnel(
        &self,
        tunnel_id: &str,
        changed_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.store.retire_tunnel(tunnel_id, changed_by, now)
    }

    /// Clear bit 13 of `operational_bitmap` to un-retire a tunnel.
    ///
    /// Reverses a prior `retire_tunnel`. The tunnel re-enters active reads
    /// (`all_active_tunnels`) and the dreaming suppression set once persisted.
    /// Throws `TunnelNotFound` if no non-tombstoned tunnel with `tunnel_id` exists.
    pub fn unretire_tunnel(
        &self,
        tunnel_id: &str,
        changed_by: &str,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.store.unretire_tunnel(tunnel_id, changed_by, now)
    }

    /// Clear only retirement bit 13 with one atomic mutate audit event
    /// (LOCUSKIT_SPEC I-8). Missing/tombstoned rows are TunnelNotFound;
    /// an already-clear tunnel is returned unchanged with no write or event.
    pub fn unretire_tunnel_audited(&self, tunnel_id: &str, changed_by: &str, now: i64) -> Result<Tunnel, LocusKitError> {
        self.store.unretire_tunnel_audited(tunnel_id, changed_by, now)
    }

    /// Review a `Proposed` tunnel: accept → `Active`, reject → `Withdrawn`.
    /// Estate-level surface over `DrawerStore::respond_to_tunnel` — the
    /// review verb the ARIA `moot_review_tunnel` tool and the dreaming
    /// pipeline call. Only `Proposed` tunnels are reviewable; see the store
    /// method for the lifecycle guard and audit contract.
    pub fn respond_to_tunnel(
        &self,
        tunnel_id: &str,
        accept: bool,
        changed_by: &str,
        reason: Option<&str>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        self.store.respond_to_tunnel(tunnel_id, accept, changed_by, reason, now)
    }

    /// Restamp `adjective_bitmap` on a tunnel through
    /// `DrawerStore::stamp_tunnel_adjective_bitmap`: the tier never drops
    /// below the endpoint drawers' tiers or the tunnel's stored tier, and an
    /// unfileable or I-22 result is refused before any write. Used by the
    /// consolidation repair prologue (§D.6 #4) to restamp pre-existing
    /// lineage tunnels. No audit event — correction write only.
    pub fn stamp_tunnel_adjective_bitmap(
        &self,
        tunnel_id: &str,
        adj_bitmap: i64,
    ) -> Result<(), LocusKitError> {
        self.store.stamp_tunnel_adjective_bitmap(tunnel_id, adj_bitmap)
    }
}
