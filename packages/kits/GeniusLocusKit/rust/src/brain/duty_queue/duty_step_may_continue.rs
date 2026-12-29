use crate::brain::foreground_gate::ForegroundGate;

pub(crate) fn duty_step_may_continue(gate: &ForegroundGate) -> bool {
    #[cfg(any(test, feature = "test-seams"))]
    super::duty_step_probe::run_duty_step_probe();
    !gate.is_busy()
}
