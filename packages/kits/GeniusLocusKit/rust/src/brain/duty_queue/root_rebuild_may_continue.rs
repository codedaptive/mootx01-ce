use crate::brain::foreground_gate::ForegroundGate;

pub(super) fn root_rebuild_may_continue(gate: &ForegroundGate) -> bool {
    #[cfg(any(test, feature = "test-seams"))]
    super::root_rebuild_step_probe::run_root_rebuild_step_probe();
    !gate.is_busy()
}
