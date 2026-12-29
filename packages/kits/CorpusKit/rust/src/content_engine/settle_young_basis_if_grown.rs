// settle_young_basis_if_grown.rs: the post-ingest young-basis settle, which
// retrains the young, grown bases through the reindex pass and its staged
// publication.
//
// Tests: rust/tests/integration/settle_gate_recheck_tests.rs,
// settle_young_slots_only_tests.rs and passage_young_basis_settle_tests.rs.

use super::*;

impl CorpusContentEngine {
    /// Post-ingest young-basis settle: while a trainable basis is YOUNG
    /// (trained_chunk_count < `PER_DOC_AUTO_RETRAIN_STABLE_CHUNK_THRESHOLD`),
    /// ANY indexed-corpus growth retrains that basis alone from scratch and
    /// re-embeds every indexed record under it, so queries after ingest just work,
    /// matching how the named production providers behave (their vocabularies
    /// are corpus-independent). At/after the stable threshold only an explicit
    /// `reindex` retrains.
    ///
    /// The retrain is the reindex pass (`reindex_impl`) over the indexed IDs,
    /// restricted to the young, grown models, with its staged publication:
    /// those models' new vectors go to a
    /// shadow generation, and one publish commits the new basis rows with the
    /// flip of the serving generation. A pass
    /// killed or failing before that publish leaves the old basis and the old
    /// vectors serving, and the growth still owed, so the next settle retrains
    /// again. A settle that finds another reindex pass or settle running on the
    /// engine returns `Ok(false)` without retraining, the growth still owed. It
    /// asks `young_grown_model_ids` before the gate and again once it holds
    /// it, retrains the models the second answer names, and returns
    /// `Ok(false)` if none is owed. The counts and references commit at training, as in a reindex.
    ///
    /// Deterministic (a pure function of the indexed corpus), bounded (a young
    /// basis means < 50 trained chunks; each settle retrains once and the
    /// threshold caps how long the corpus stays young), and idempotent (no
    /// growth → no work).
    pub(crate) fn settle_young_basis_if_grown(
        &self,
        now_millis: i64,
        require_idle_in_flight: bool,
    ) -> CorpusKitResult<bool> {
        let (pending, in_flight) = self.ingest_queue_depth()?;
        if pending > 0 || (require_idle_in_flight && in_flight > 0) {
            return Ok(false);
        }

        if self.young_grown_model_ids()?.is_empty() {
            return Ok(false);
        }
        // One pass at a time: while a reindex or another settle holds the pass,
        // this settle retrains nothing and the growth stays owed to the next.
        // Counted here, where the settle decides to take the gate, so a test
        // sees the settle reach it whatever lock the attempt below uses.
        #[cfg(feature = "test-seams")]
        self.run_before_settle_gate();
        #[cfg(feature = "test-seams")]
        self.reindex_pass_tries.fetch_add(1, Ordering::AcqRel);
        let Some(_pass) = self.try_lock_reindex_pass() else {
            return Ok(false);
        };
        // Holding the gate, the settle asks again: a pass that ran before it
        // took the gate may have made the basis stable or caught it up, and
        // none can run past the gate now. `lock_reindex_pass` is never called
        // here: the gate's Mutex is not re-entrant.
        let selected = self.young_grown_model_ids()?;
        if selected.is_empty() {
            return Ok(false);
        }
        // The reindex's Find step (SPEC B-30): a selected model's shadow a
        // stopped settle or reindex left building is resumed, not begun again.
        // The settle owns every trainable model's building shadow. One outside
        // the pass ends first: the store routes a model's writes to its building
        // shadow, so it would take the stable vectors of a record the pass
        // writes for that model and then end unpublished. The pass's own shadows it did not
        // publish end after it; a failed read of the indexed IDs ends them too.
        // A record ingested while an outside shadow was building has its vector
        // for that model only in the shadow, yet a coverage row at the model's
        // current digest; the abandon drops the vector and keeps the row. So the
        // pass reads no coverage for an abandoned model and writes it for every
        // record into its serving generation (`settle_scope`).
        let (owned, outside): (Vec<String>, Vec<String>) =
            self.owned_building_shadows()?.into_iter().partition(|id| selected.contains(id));
        if !outside.is_empty() {
            let refs: Vec<&str> = outside.iter().map(String::as_str).collect();
            self.vector_store
                .abandon_shadow_generation(&refs)
                .map_err(|e| CorpusKitError::StoreUnavailable(format!("{e:?}")))?;
        }
        let outcome = self.indexed_content_ids().and_then(|ids| {
            self.reindex_impl(now_millis, None, None, None, &owned, Some(ids), Some(selected.as_slice()), &outside)
        });
        self.settle_owned_shadows(&owned, outcome)?;
        Ok(true)
    }
}
