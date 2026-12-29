use super::alpha_reader::alpha_reader;
use super::receipt_from_report::receipt_from_report;
use super::{V2DreamAdmission, V2DreamLower, V2DreamRequest, V2DreamSourceOutcome, V2GeniusLocusDreamLower};

impl V2DreamLower for V2GeniusLocusDreamLower {
    fn run(
        &self,
        admission: &V2DreamAdmission,
        request: &V2DreamRequest,
    ) -> Result<V2DreamSourceOutcome, ()> {
        if request.estate_id.is_some_and(|id| id != admission.estate_id) {
            return Err(());
        }
        let ticket = {
            let mut coordinator = self.coordinator.lock().map_err(|_| ())?;
            coordinator.request_matrix_refresh(&admission.estate_handle, admission.now_millis,
                Default::default(), false).map_err(|_| ())?.1
        };
        ticket.wait().map_err(|_| ())?;
        let coordinator = self.coordinator.lock().map_err(|_| ())?;

        // The admitted instant at its full millisecond.
        let now_seconds = admission.now_millis as f64 / 1_000.0;
        let policy = neuron_kit::DreamingPolicy::default();
        let reader = alpha_reader(&coordinator, admission, &policy).map_err(|_| ())?;
        let mut sink = neuron_kit::EstateDreamingSink::new(
            &coordinator,
            admission.estate_handle.clone(),
            admission.now_millis,
        );
        let mut daemon = neuron_kit::DreamingDaemon::new(policy);
        let report = daemon.run_cycle(
            now_seconds,
            &admission.session_id,
            &reader,
            &neuron_kit::RecallTraceRewardSource,
            &mut sink,
        );
        let hunt = coordinator
            .hunt_contradictions(
                &admission.estate_handle, "minilm-v6", 500, None, 64, admission.now_millis,
            )
            .map_err(|_| ())?;

        // Resolve association sweep probe limit from the `associates` mode:
        //   "all"    → full-estate pass, bounded by DREAM_ASSOCIATE_ALL_MODE_MAX_PROBE
        //   "off"    → skip the sweep entirely; associations fields are absent
        //   "recent" → same path as None (DEFAULT_PROBE_LIMIT, 50 probes); named default
        //   None     → same path as "recent"; absent value takes the default cadence
        // "recent" and None are deliberately identical: the decoder stores "recent" as
        // Some("recent"), but neither matches Some("off") or Some("all"), so both fall
        // through to the else-branch. Test
        // dream_associates_absent_and_recent_are_identical in tests/integration/dispatch_tests.rs proves
        // this through a single-estate three-pass design: a first pass with associates
        // absent settles the estate, a second pass with "recent" probes the same default
        // window and adds zero new associations, a third pass with "all" reaches past
        // the default window and adds more. A probe-limit divergence between None and
        // "recent" would cause the second pass to reach drawers the first never probed,
        // add more than zero, and fail the gate.
        let associates_mode = request.associates.as_deref().map(str::to_lowercase);
        let (associations_written, associations_non_unique_probes) =
            if associates_mode.as_deref() == Some("off") {
                (None, None)
            } else {
                let probe_limit: usize = if associates_mode.as_deref() == Some("all") {
                    crate::recipe_tools::DREAM_ASSOCIATE_ALL_MODE_MAX_PROBE_PUB
                } else {
                    genius_locus_kit::brain::signals::vector_similarity::VectorSimilaritySignal::DEFAULT_PROBE_LIMIT
                };
                let sweep = coordinator
                    .associate_sweep(&admission.estate_handle, Some(probe_limit), admission.now_millis)
                    .map_err(|_| ())?;
                (Some(sweep.written as u64), Some(sweep.non_unique_probes as u64))
            };
        let subjects_backfilled = if coordinator
            .subject_producer_pipeline(&admission.estate_handle)
            .is_some()
        {
            let debt = coordinator
                .estate_for(&admission.estate_handle)
                .ok()
                .and_then(|estate| estate.count_subject_debt().ok())
                .unwrap_or(0);
            if debt > 0 {
                Some(
                    coordinator
                        .subject_backfill_sweep(&admission.estate_handle, 32, admission.now_millis)
                        .map_err(|_| ())?
                        .written as u64,
                )
            } else {
                None
            }
        } else {
            None
        };
        Ok(V2DreamSourceOutcome::Completed(receipt_from_report(
            report,
            hunt.proposed.len() as u64,
            hunt.borderline.len() as u64,
            subjects_backfilled,
            associations_written,
            associations_non_unique_probes,
        )))
    }
}
