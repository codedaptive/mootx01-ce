//! `ServeTransport`: How the process serving an estate was started.

/// How the process serving an estate was started. A stdio serve is stateless
/// and does only what it is asked: an import encodes and returns, and the
/// caller runs `mootx01 drain` or `moot_reindex` for the basis. The resident
/// daemon owns the estate's upkeep, so an import there queues the retrain
/// for the resident's own duty worker.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServeTransport {
    Stdio,
    Resident,
}
