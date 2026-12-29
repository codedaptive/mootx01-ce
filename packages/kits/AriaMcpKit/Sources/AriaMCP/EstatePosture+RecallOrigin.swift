// EstatePosture+RecallOrigin.swift — the recall origin a serve's posture gives a memory search.

import GeniusLocusKit

extension EstatePosture {
    /// `.internal` when frozen, else `.external`: a frozen search writes no
    /// recall-trace rows. `ToolDispatcher` and `FirstPartyProviderExecutor` both
    /// read it; the Rust twin is the origin `rust/src/v2/estate_memory.rs`
    /// passes to `GLKRecallRequest::new`.
    var recallOrigin: RecallOrigin { self == .frozen ? .internal : .external }
}
