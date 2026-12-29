#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EstateDiagnosticsOperation {
    Status,
    Map,
    Ping,
    Drain,
    Rebuild,
    Timing,
}
