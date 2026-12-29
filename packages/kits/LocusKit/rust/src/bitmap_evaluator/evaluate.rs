use super::*;

impl BitmapEvaluator {
    // -----------------------------------------------------------------
    // Public entry point
    // -----------------------------------------------------------------

    /// Evaluate `frame` against `drawers`.
    ///
    /// `drawers` is the pre-fetched non-tombstoned row set —
    /// fingerprint pruning (§ 7.9.4 step 1) lives on
    /// [`BitmapEvaluator::container_survives`] and runs in the recall
    /// path ahead of this call. The evaluator handles tombstone
    /// exclusion at the bitmap tier in case the caller's pre-filter
    /// ever loosens.
    ///
    /// `store` supplies audit events for historical reconstruction via
    /// `AuditLogFold::project_state_at` and bodies for event-time ties when
    /// admitted rows hold empty content. Bodies are ordering keys only;
    /// returned rows retain their held content. The `DrawerStore` reference
    /// is borrowed because the evaluator never retains state across calls.
    ///
    /// Propagates substrate errors from historical reconstruction and
    /// the batched tie-body read.
    pub fn evaluate(
        frame: &RecallFrame,
        drawers: &[Drawer],
        store: &dyn DrawerStore,
        node_names: &BTreeMap<String, (String, String)>,
    ) -> Result<Vec<Drawer>, LocusKitError> {
        Self::evaluate_with_chain(
            &Self::insert_defaults(&frame.filter_chain, true),
            frame,
            drawers,
            store,
            node_names,
            true,
        )
    }

    /// Evaluates `frame` and reports rows withheld only by the implicit
    /// sensitivity ceiling.
    ///
    /// The count evaluates the same loaded candidates without that default,
    /// retaining every other default and caller-supplied predicate. An
    /// explicit sensitivity filter suppresses the default and reports zero.
    pub fn evaluate_result(
        frame: &RecallFrame,
        drawers: &[Drawer],
        store: &dyn DrawerStore,
        node_names: &BTreeMap<String, (String, String)>,
    ) -> Result<BitmapEvaluationResult, LocusKitError> {
        let rows = Self::evaluate_with_chain(
            &Self::insert_defaults(&frame.filter_chain, true),
            frame,
            drawers,
            store,
            node_names,
            true,
        )?;

        if frame.filter_chain.iter().any(Self::is_bitmap_sensitivity_filter) {
            return Ok(BitmapEvaluationResult {
                rows,
                withheld_by_sensitivity: 0,
            });
        }

        let rows_without_default_ceiling = Self::evaluate_with_chain(
            &Self::insert_defaults(&frame.filter_chain, false),
            frame,
            drawers,
            store,
            node_names,
            false,
        )?;
        Ok(BitmapEvaluationResult {
            withheld_by_sensitivity: rows_without_default_ceiling.len() - rows.len(),
            rows,
        })
    }

    /// Counts admitted rows with the rows pass's defaults, without ordering
    /// or reading bodies for ties in the recall window-doubling loop.
    pub(crate) fn admitted_count(
        frame: &RecallFrame,
        drawers: &[Drawer],
        store: &dyn DrawerStore,
        node_names: &BTreeMap<String, (String, String)>,
    ) -> Result<usize, LocusKitError> {
        Ok(Self::evaluate_with_chain(
            &Self::insert_defaults(&frame.filter_chain, true),
            frame,
            drawers,
            store,
            node_names,
            false,
        )?.len())
    }
}
