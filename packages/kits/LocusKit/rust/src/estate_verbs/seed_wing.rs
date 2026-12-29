use crate::default_wings::{DEFAULT_WINGS, HINT_ADDED_BY, HINT_ROOM, HINT_UDC_CODE};
use crate::drawer::Drawer;
use crate::drawer_store::SUBJECT_LENGTH_CONTRACT;
use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::estate_types::LatticeAnchor;
use uuid::Uuid;

impl Estate {
    // -----------------------------------------------------------------------
    // seed_wing
    // -----------------------------------------------------------------------

    /// Seed a named wing by writing a hint memory into the `AI_Charter_Hint` room.
    ///
    /// Wings are node rows in the `nodes` table (node-tree integrity).
    /// `seed_wing` resolves `wing_name` to a wing node (create-on-demand
    /// via NodeStore) and files the hint drawer under it. Other capture
    /// paths resolve wing via `CaptureFrame.wing`, falling back to
    /// `DEFAULT_WING_NAME` when no wing is supplied.
    ///
    /// `seed_wing` routes through `DrawerStore::add_drawer` (the same
    /// structural chokepoint as `capture`) so the container fingerprint OR
    /// aggregate is maintained. The hint drawer is filed with:
    /// - `wing`: the supplied `wing_name`
    /// - `room`: `HINT_ROOM` ("AI_Charter_Hint")
    /// - `added_by`: `HINT_ADDED_BY` ("estate-provision") — honest provenance only
    /// - `embedding_model_id`: the caller-supplied model id (normal embedding)
    /// - `lattice_anchor`: UDC "001" (Knowledge class — spec I-5)
    ///
    /// `seed_wing` performs the covered ROW write only; the GLK caller
    /// enqueues the hint onto the Corpus encode stream
    /// (`seed_default_wings`), which is what delivers BM25/vector
    /// indexing and drain-stage distillation for the hints.
    ///
    /// Idempotent at the business level: re-seeding an already-seeded wing
    /// adds a second hint drawer, but the seven default wings are seeded
    /// exactly once at `provision`. GeniusLocusKit's seed loop is the only
    /// caller in production.
    ///
    /// Returns an error if `wing_name` is empty.
    pub fn seed_wing(
        &self,
        wing_name: &str,
        hint: &str,
        embedding_model_id: &str,
        now: i64,
    ) -> Result<Drawer, LocusKitError> {
        if wing_name.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "seed_wing: wing_name must not be empty".to_string(),
            ));
        }
        // resolve wing/room to node IDs via NodeStore's
        // create-on-demand resolution, same as the capture verb.
        let node_store = self.node_store.as_ref().ok_or_else(|| {
            LocusKitError::DatabaseUnavailable(
                "seed_wing: NodeStore not available — estate not fully initialized".to_string(),
            )
        })?;
        let root = node_store.root_node()?.ok_or_else(|| {
            LocusKitError::DatabaseUnavailable(
                "seed_wing: estate root node not found — estate not provisioned".to_string(),
            )
        })?;
        let wing_node = node_store.create_node(wing_name, root.id, now)?;
        let room_node = node_store.create_node(HINT_ROOM, wing_node.id, now)?;

        // Canonical charter identity: roster wings get a FIXED drawer id and
        // the FIXED CHARTER_SEED_UNIX_MS filing instant (see default_wings.rs
        // for the recency-exclusion and determinism rationale). Node creation
        // above keeps the caller's `now` — only the drawer row is pinned. A
        // wing not in the default roster falls back to random id + `now`.
        let roster_index = DEFAULT_WINGS.iter().position(|w| w.name == wing_name);
        let drawer_id = roster_index
            .map(crate::default_wings::charter_drawer_id)
            .unwrap_or_else(|| Uuid::new_v4().to_string());
        let charter_stamp = if roster_index.is_some() {
            crate::default_wings::CHARTER_SEED_UNIX_MS
        } else {
            now
        };
        let lattice_anchor = LatticeAnchor::udc(HINT_UDC_CODE);
        let mut drawer = Drawer::new(
            drawer_id,
            hint.to_string(),
            room_node.id.to_string(),
            HINT_ADDED_BY.to_string(),
            charter_stamp,
            embedding_model_id.to_string(),
        );
        drawer.udc_code = lattice_anchor.udc_code;
        drawer.udc_facets = lattice_anchor.udc_facets;
        // Structural seeds emit their own subject (SPEC § 14): a hint drawer
        // exists in EVERY estate, so a NULL subject here would be permanent,
        // unpayable debt in every debt count. Deterministic — the wing name
        // states exactly what the hint asserts. Distinct pipeline tag so a
        // regeneration sweep can target seeds.
        drawer.subject = Some(
            format!("Charter hint: how to use the {wing_name} wing.")
                .chars()
                .take(SUBJECT_LENGTH_CONTRACT)
                .collect(),
        );
        drawer.subject_pipeline_version = Some("seed-v1".to_string());
        drawer.subject_at = Some(charter_stamp);
        // add_drawer maintains the container fingerprint OR aggregate
        // (spec § 11.5), identical to the capture path. No separate
        // fingerprint call needed — coverage is structurally guaranteed.
        self.store.add_drawer(&drawer, now)?;
        Ok(drawer)
    }
}
