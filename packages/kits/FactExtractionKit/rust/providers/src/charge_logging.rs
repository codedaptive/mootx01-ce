/// The admission charge for a package with an export receipt: the measured peak
/// when it is at least `installed`, else `installed`. When the measured peak is
/// below `installed` it passes one log line (no trailing newline) naming `label`
/// to `log`, and otherwise calls `log` not at all; no measured peak charges
/// `installed` silently. Callers: the Tiny's `OnnxTinyPackage::charged_peak_bytes`
/// and the judge's `fact_judge_runtime::descriptor::descriptor_logging`. Swift twin: `chargeLogging`.
pub(crate) fn charge_logging(measured_peak_bytes: Option<i64>, installed: i64, label: &str, mut log: impl FnMut(&str)) -> i64 {
    match measured_peak_bytes {
        Some(measured) if measured < installed => {
            log(&format!(
                "FactExtractionKit: {label} export receipt measured_peak_bytes {measured} is below installed {installed}; charging installed"
            ));
            installed
        }
        Some(measured) => measured,
        None => installed,
    }
}
