use crate::error::LocusKitError;
use crate::estate::Estate;
use crate::frames::LearnFrame;
use uuid::Uuid;
use substrate_kernel::bit_field;

impl Estate {
    // MARK: - learn

    /// Bring an external reference into the estate, grounded against its
    /// source. Per spec § 7.8.2 / cookbook §10.9.
    ///
    /// The reference's genuine lattice anchor is derived from
    /// `frame.source` — a `SourceCatalogEntry` carries the source's
    /// classified lattice position, which the learned reference inherits.
    /// No sentinel anchor is ever fabricated. The verb:
    ///
    /// 1. Validates `frame.handle` is non-empty — the only fail-loud path
    ///    on a normal call (`LocusKitError::InvalidContent`).
    /// 2. Catalogs `frame.source` durably if no entry already holds its
    ///    handle (idempotent by source handle), then resolves the catalog
    ///    entry whose anchor the reference inherits.
    /// 3. Writes a `LearnedReference` anchored to the catalog entry's
    ///    genuine anchor, with `source_catalog_id` pointing at it and the
    ///    operational bitmap encoding `mode` (bit 12) and `refresh_policy`
    ///    (bits 0–5) per cookbook § 2.4.
    ///
    /// - `now` is epoch milliseconds (deterministic write timestamp).
    pub fn learn(
        &self,
        frame: LearnFrame,
        now: i64,
    ) -> Result<crate::learned_reference::LearnedReference, LocusKitError> {
        // Fail loud only on genuinely invalid input. An empty reference
        // handle has nothing to point at — there is no reference to learn.
        if frame.handle.is_empty() {
            return Err(LocusKitError::InvalidContent(
                "learn: handle must not be empty".to_string(),
            ));
        }

        // Resolve (or catalog) the source. The source carries the genuine
        // anchor; cataloging is idempotent by source handle so repeated
        // learns from one source share a single catalog entry.
        let catalog_entry = match self
            .store
            .source_catalog_entry_for_handle(&frame.source.handle)?
        {
            Some(existing) => existing,
            None => {
                self.store.add_source_catalog_entry(&frame.source)?;
                frame.source.clone()
            }
        };

        // Encode mode (bit 12) and refresh policy (bits 0–5) into the
        // operational bitmap per cookbook § 2.4. The source acquisition
        // axis (bits 13–18) maps from the catalog entry's kind so the
        // reference records the channel it arrived through.
        let mut operational: i64 = 0;
        operational =
            bit_field::write_field(frame.refresh_policy.raw_value(), operational, 0, 6);
        operational = bit_field::write_flag(
            frame.mode == crate::learned_reference::LearnMode::ByIngestion,
            operational,
            12,
        );
        operational =
            bit_field::write_field(catalog_entry.kind.raw_value(), operational, 13, 6);

        let mut reference = crate::learned_reference::LearnedReference::new(
            Uuid::new_v4().to_string(),
            catalog_entry.id.clone(),
            frame.handle.clone(),
            // Genuine anchor, inherited from the source's catalog entry —
            // never a sentinel.
            catalog_entry.lattice_anchor.clone(),
            "learn".to_string(),
            now,
        );
        reference.operational_bitmap = operational;
        self.store.add_learned_reference(&reference)?;
        Ok(reference)
    }
}
