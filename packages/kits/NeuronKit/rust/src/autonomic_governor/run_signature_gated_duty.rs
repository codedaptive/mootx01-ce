pub(super) fn run_signature_gated_duty(
    label: &str,
    now_epoch_secs: f64,
    cadence_ms: u64,
    last_fired_secs: &mut Option<f64>,
    read_signature: impl FnOnce() -> Option<Result<String, String>>,
    duty: impl FnOnce(String),
) -> bool {
    if last_fired_secs.is_some_and(|last| (((now_epoch_secs - last) * 1000.0) as u64) < cadence_ms) {
        return false;
    }
    match read_signature() {
        Some(Err(e)) => {
            eprintln!("AutonomicGovernor: {label}: {e}");
            false
        }
        Some(Ok(signature)) => {
            *last_fired_secs = Some(now_epoch_secs);
            duty(signature);
            true
        }
        None => {
            *last_fired_secs = Some(now_epoch_secs);
            true
        }
    }
}
