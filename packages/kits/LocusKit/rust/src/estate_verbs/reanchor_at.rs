use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    /// Reanchor a drawer to a different room and/or lattice position at the
    /// caller's instant.
    ///
    /// Moves the row's placement: `to_room`/`to_wing` resolve to a new
    /// room node and update `parent_node_id` via NodeStore;
    /// `to_lattice` updates the lattice anchor columns. At least one must
    /// be supplied (belt-and-suspenders; the primary empty check is GLK's
    /// boundary). An absent row returns `LocusKitError::DrawerNotFound`.
    ///
    /// Delegates to `DrawerStore::reanchor_gated`, which reads the row,
    /// admits a `Mutate` event through the gate (a self-loop on each Cluster-A
    /// state: active, pending, contested and accepted; other states are refused),
    /// carrying the anchor delta via before/after anchor, and writes the updated
    /// columns + the sealed audit event. The three bitmaps are unchanged.
    ///
    /// `now` is epoch milliseconds: the audit event's HLC physical time and the
    /// creation time of any room or wing node the move creates. This verb reads
    /// no clock. It is the Rust twin of Swift's `Estate.reanchor(..., now:)`.
    pub fn reanchor_at(
        &self,
        row_id: &str,
        to_room: Option<&str>,
        to_wing: Option<&str>,
        to_lattice: Option<crate::estate_types::LatticeAnchor>,
        now: i64,
    ) -> Result<(), LocusKitError> {
        if to_room.is_none() && to_wing.is_none() && to_lattice.is_none() {
            return Err(LocusKitError::InvalidContent(
                "reanchor requires toRoom, toWing, or toLattice".to_string(),
            ));
        }
        // Wing non-empty invariant: when to_wing is supplied it must be
        // non-empty. An empty wing string would create a nameless wing
        // node and violate the same invariant the capture path enforces.
        // Mirror the capture-path guard so reanchor cannot produce estate
        // state that capture would refuse to create.
        if let Some(w) = to_wing {
            if w.trim().is_empty() {
                return Err(LocusKitError::InvalidContent(
                    "reanchor: to_wing must not be empty or whitespace-only".to_string(),
                ));
            }
        }
        // Room non-empty invariant: mirror the capture-path guard. An empty
        // room is the ContainerFingerprintStore wing-rollup sentinel and is
        // excluded from room_level_entries — a drawer reanchored to "" is
        // skipped by pruned recall paths (hidden from recall).
        if let Some(r) = to_room {
            if r.is_empty() {
                return Err(LocusKitError::InvalidContent(
                    "reanchor: to_room must not be empty".to_string(),
                ));
            }
        }
        // UDC non-empty invariant (spec I-5): mirror the capture-path guard.
        if let Some(ref l) = to_lattice {
            if l.udc_code.is_empty() {
                return Err(LocusKitError::InvalidContent(
                    "reanchor: to_lattice.udc_code must not be empty (spec I-5)".to_string(),
                ));
            }
        }
        if self.store.get_drawer(row_id)?.is_none() {
            return Err(LocusKitError::DrawerNotFound {
                id: row_id.to_string(),
            });
        }
        let changed_by = self
            .store
            .read_manifest()
            .map(|m| m.owner_identifier)
            .unwrap_or_default();
        let changed_by = if changed_by.is_empty() {
            "estate".to_string()
        } else {
            changed_by
        };
        self.store.reanchor_gated(
            row_id,
            to_room,
            to_wing,
            to_lattice,
            &changed_by,
            Some("reanchored via Estate.reanchor"),
            now,
        )
    }
}
