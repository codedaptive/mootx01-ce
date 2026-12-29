/// The admission charge of a model whose export receipt may carry a measured
/// peak: no measured peak charges `installed`; a measured peak at least
/// `installed` is charged as measured; a measured peak below `installed`
/// charges `installed` and passes `log` one line naming `label`, since the
/// receipt is a file on disk, not an authority. `log` is called at most once,
/// and only in that last case; the caller picks the sink (OSLog in the
/// product, a collecting closure in a test).
///
/// Rust twin: `crate::charge_logging`, which writes the same line.
func chargeLogging(measuredPeakBytes: Int64?, installed: Int64, label: String, log: (String) -> Void) -> Int64 {
    guard let measured = measuredPeakBytes else { return installed }
    guard measured < installed else { return measured }
    log("FactExtractionKit: \(label) export receipt measured_peak_bytes \(measured) is below installed \(installed); charging installed")
    return installed
}
