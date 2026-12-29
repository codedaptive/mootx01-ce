use crate::telemetry_off_environment_key::TELEMETRY_OFF_ENVIRONMENT_KEY;
use crate::telemetry_off_value::TELEMETRY_OFF_VALUE;

/// Sets `ORT_DISABLE_TELEMETRY=1` in the process environment so ONNX Runtime's
/// telemetry never starts.
///
/// Call this first in `main`, before any thread starts. This is the only safe
/// time to write the process environment: `set_var` can race a `getenv` on
/// another thread. `initialize` writes the variable only if it does not read
/// `"1"`, so setting it here prevents a later write during initialization.
pub fn disable_telemetry_at_program_start() {
    write_telemetry_off(|key, value| std::env::set_var(key, value));
}

fn write_telemetry_off(set_environment: impl FnOnce(&str, &str)) {
    set_environment(TELEMETRY_OFF_ENVIRONMENT_KEY, TELEMETRY_OFF_VALUE);
}

#[cfg(test)]
#[path = "disable_telemetry_at_program_start_tests.rs"]
mod tests;
