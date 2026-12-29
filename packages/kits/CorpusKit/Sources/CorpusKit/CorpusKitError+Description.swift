// CorpusKitError+Description.swift
//
// The text of each CorpusKitError. It equals, byte for byte, the Rust port's
// `impl std::fmt::Display for CorpusKitError` in rust/src/error/corpus_kit_error.rs, so both
// ports report the same message for the same error. Payload strings are
// written raw, with no quoting or escaping.
//
// Rust's Display writes the skip reason with `{:?}`, its derived Debug form
// (`DocumentLimit { actual: 5, limit: 4 }`), so the reason is spelled that way
// here. The spelling lives in a fileprivate helper rather than a conformance on
// RetrainingSkipReason, so that type gains no description of its own.

extension CorpusKitError: CustomStringConvertible {
    public var description: String {
        switch self {
        case .encodingFailure(let s): return "encoding failure: \(s)"
        case .decodingFailure(let s): return "decoding failure: \(s)"
        case .tokenizerUnavailable(let s): return "tokenizer unavailable: \(s)"
        case .modelUnavailable(let s): return "model unavailable: \(s)"
        case .embeddingFailed(let s): return "embedding failed: \(s)"
        case .storeUnavailable(let s): return "store unavailable: \(s)"
        case .migrationRequired(let stored, let required):
            return "CorpusKit store is at schema version \(stored), below the required \(required); run mootx01 upgrade"
        case .drainTimeout(let pending, let inFlight):
            return "encode drain made no progress: \(pending) pending, \(inFlight) in flight"
        case .notTrainable(let s): return "not trainable: \(s)"
        case .attachedModeViolation(let s): return "attached-mode violation: \(s)"
        case .invalidConfiguration(let s): return "invalid configuration: \(s)"
        case .staleRevision(let s): return "stale revision: \(s)"
        case .counterExhausted: return "HLC counter exhausted"
        case .ingestAccountingMaintenanceRequired: return "ingest accounting maintenance required"
        case .retrainingSkipped(let reason): return "retraining skipped: \(rustDebugText(reason))"
        }
    }
}

/// The Rust derived-Debug spelling of a skip reason.
fileprivate func rustDebugText(_ reason: RetrainingSkipReason) -> String {
    switch reason {
    case .documentLimit(let actual, let limit): return "DocumentLimit { actual: \(actual), limit: \(limit) }"
    case .cancelled: return "Cancelled"
    case .deadlineExceeded: return "DeadlineExceeded"
    }
}
