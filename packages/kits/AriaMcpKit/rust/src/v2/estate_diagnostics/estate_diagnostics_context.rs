/// Request identity is carried from selected-surface admission through the
/// direct authority call. It prevents a provider from treating diagnostics as
/// anonymous default-estate reads and pins the build serial returned by ping.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EstateDiagnosticsContext {
    pub caller_binding: String,
    pub session_id: String,
    pub clock_millis: i64,
    pub build_serial: String,
    /// Plugin/binary version-skew advisory. Empty string means no skew to
    /// report; a non-empty value is included as `version_skew` in the
    /// structured data of `moot_estate_ping` and `moot_estate_status`.
    pub version_skew: String,
    /// Upstream-release advisory, evaluated from the host provider for
    /// `moot_estate_ping` and `moot_estate_status` only. `None` for all
    /// other operations and when no provider is wired. Evaluated at call time
    /// in `surface::execute_estate_diagnostics` before the context is built
    /// (the surface is synchronous), not stored as a closure.
    pub update_advisory: Option<String>,
}
