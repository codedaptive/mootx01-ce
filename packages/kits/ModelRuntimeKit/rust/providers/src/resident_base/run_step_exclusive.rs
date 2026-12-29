use std::sync::Mutex;
use model_runtime_kit::RuntimeFailure;

pub(crate) fn run_step_exclusive<S, T>(
    session: Option<&Mutex<S>>,
    run: impl FnOnce(&mut S) -> Result<T, RuntimeFailure>,
) -> Result<T, RuntimeFailure> {
    let mut guard = session.ok_or(RuntimeFailure::UnsupportedPackage)?
        .lock().map_err(|_| RuntimeFailure::InferenceFailed)?;
    run(&mut guard)
}
