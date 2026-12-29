//! `EstateCoordinator::sensitivity_withheld_count_for_drawers`.

use super::*;

impl EstateCoordinator {
    pub(super) fn sensitivity_withheld_count_for_drawers(
        &self,
        handle: &EstateHandle,
        frame: &RecallFrame,
        drawers: &[Drawer],
    ) -> usize {
        let Some(store) = self.recall_stores.get(handle) else { return 0; };
        let node_names = build_node_name_map(self.node_stores.get(handle), drawers)
            .into_iter()
            .collect::<BTreeMap<_, _>>();
        BitmapEvaluator::evaluate_result(frame, drawers, store.as_ref(), &node_names)
            .map(|result| result.withheld_by_sensitivity)
            .unwrap_or(0)
    }
}
