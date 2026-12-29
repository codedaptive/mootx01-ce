// RecallArguments.swift
//
// The arguments of `moot_memory_search` for `GET /api/lane/recall`.

/// `{"query"}`. No estate is named: the call reads the lane session's estate,
/// the daemon's default.
struct RecallArguments: Encodable, Sendable {
    let query: String
}
