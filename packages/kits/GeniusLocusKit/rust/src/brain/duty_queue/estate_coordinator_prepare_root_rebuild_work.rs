use std::sync::atomic::Ordering;

use super::{DutyKind, DutyModelPhase, DutyPaid};
use crate::coordinator::{root_rebuild_meta_pending, EstateCoordinator, RootRebuildWork};
use crate::EstateHandle;

impl EstateCoordinator {
    pub(super) fn prepare_root_rebuild_work(&self, handle: &EstateHandle, now_millis: i64) -> DutyModelPhase {
        let Some(watch) = self.room_rollup_watches.borrow().get(handle).cloned() else {
            return DutyModelPhase::Paid(DutyPaid::default());
        };
        let pending = self.estate_for(handle).map_err(|e| e.to_string()).and_then(|estate|
            root_rebuild_meta_pending(estate).map(|pending| (estate, pending))
                .map_err(|e| format!("root rebuild debt: {e}")));
        match pending {
            Err(text) => DutyModelPhase::RootRebuild(Err(Self::duty_failure(DutyKind::RootRebuild, text))),
            Ok((_, false)) => DutyModelPhase::Paid(DutyPaid::default()),
            Ok((estate, true)) => DutyModelPhase::RootRebuild(Ok(RootRebuildWork {
                estate: estate.clone(),
                landed: watch.rollups_landed.load(Ordering::SeqCst),
                watch,
                now_millis,
            })),
        }
    }
}
