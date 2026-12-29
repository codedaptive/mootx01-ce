use std::sync::{Arc, Mutex, PoisonError};
use crate::compile_ahead::{CompileAheadQueue, CompileOutcome, ModelUnitCompile};
use super::{HostState, ModelComputeUnit, ModelHost};

impl ModelHost {
    pub fn recheck_after_compile(&self, model: &str, unit: ModelComputeUnit, compiles: &[ModelUnitCompile], queue_holds_more: bool) {
        recheck(&self.state, model, unit, compiles, queue_holds_more);
    }

    pub fn recheck_after_compiles_on(&self, queue: &Arc<CompileAheadQueue>) {
        let state = Arc::downgrade(&self.state);
        let weak_queue = Arc::downgrade(queue);
        let id = queue.on_compiled(move |model, unit, compiles| {
            let Some(state) = state.upgrade() else { return };
            let queue_holds_more = weak_queue.upgrade().is_some_and(|queue| queue.holds_job_for(model));
            recheck(&state, model, unit, compiles, queue_holds_more);
        });
        self.registrations.lock().unwrap_or_else(PoisonError::into_inner).push((Arc::clone(queue), id));
    }
}

fn recheck(state: &Mutex<HostState>, model: &str, unit: ModelComputeUnit, compiles: &[ModelUnitCompile], queue_holds_more: bool) {
    let landed = compiles.iter().any(|compile| compile.model == model && compile.unit == unit
        && matches!(compile.outcome, CompileOutcome::Compiled | CompileOutcome::AlreadyCompiled));
    let mut state = state.lock().unwrap_or_else(PoisonError::into_inner);
    if landed { state.compile_landed(model, unit, queue_holds_more); }
    if !queue_holds_more { state.advertise_held(model); }
}
