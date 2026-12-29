use super::OnnxTinyPackage;
use crate::charge_logging::charge_logging;

/// The package name the Tiny's charge log line carries.
pub(super) const CHARGE_LABEL: &str = "Tiny";

impl OnnxTinyPackage {
    /// The admission charge: the measured peak when it is at least the installed
    /// bytes, else the installed bytes with one line on stderr (see
    /// `crate::charge_logging`); no measured peak charges the installed bytes.
    pub fn charged_peak_bytes(measured_peak_bytes: Option<i64>, installed: i64) -> i64 {
        // The crate has no logging facade, so the SPEC's one log line goes to stderr.
        charge_logging(measured_peak_bytes, installed, CHARGE_LABEL, |line| eprintln!("{line}"))
    }
}
