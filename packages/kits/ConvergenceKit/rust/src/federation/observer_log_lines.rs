// Observer diagnostics cross worker-thread boundaries; tests select their own
// table's lines without clearing diagnostics collected by parallel tests.
#[cfg(test)]
pub(super) static OBSERVER_LOG_LINES: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());
