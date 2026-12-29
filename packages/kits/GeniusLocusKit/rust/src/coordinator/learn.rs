//! `EstateCoordinator::learn`: Ingest a learned reference into the estate addressed by `handle`.

use super::*;

impl EstateCoordinator {
    // MARK: - learn

    /// Ingest a learned reference into the estate addressed by `handle`.
    ///
    /// `learn` is grounding-driven per AriaLexiconLib's flow taxonomy. Delegates
    /// to `locus_kit::Estate::learn`. Validates the handle first so a stale
    /// handle raises `EstateNotOpen` uniformly, matching the other verbs.
    ///
    /// The `frame` carries the `SourceCatalogEntry` whose genuine lattice
    /// anchor the learned reference inherits — `Estate::learn` derives a real
    /// anchor from the source rather than fabricating a sentinel.
    /// `Estate::learn` fails loud with
    /// `LocusKitError::InvalidContent` only on genuinely invalid input (an
    /// empty reference handle); `remap` converts substrate errors to the
    /// typed `VerbError` surface.
    ///
    /// `now` is explicit per the Rust substrate's determinism convention.
    pub fn learn(
        &self,
        handle: &EstateHandle,
        frame: GlkLearnFrame,
        now: i64,
    ) -> Result<locus_kit::learned_reference::LearnedReference, VerbDispatchError> {
        // A recall's cached fetch never outlives this write.
        self.bump_recall_generation(handle);
        let estate = self.estate_for_verb(handle)?;
        // Map GLK-level LearnFrame to the LocusKit-internal LearnFrame at the
        // dispatch boundary — same pattern as ProposeFrame → LocusProposeFrame.
        // Field layout is identical; translation is a field-level destructure.
        let locus_frame = LocusLearnFrame {
            source: frame.source,
            handle: frame.handle,
            mode: frame.mode,
            refresh_policy: frame.refresh_policy,
        };
        estate.learn(locus_frame, now).map_err(|e| remap("learn", &uuid_to_str(&handle.estate_uuid), e).into())
    }
}
