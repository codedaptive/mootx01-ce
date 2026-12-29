// FactReviewListArguments.swift
//
// The arguments of `moot_fact_search` for `GET /api/lane/facts`.

/// `{"filter": "provisional", "limit": 500}`: the facts awaiting review, up to
/// the daemon's largest limit. `FactReviewListPayload` treats a raw list of
/// `limit` facts as possibly cut.
struct FactReviewListArguments: Encodable, Sendable {
    /// The daemon's largest `moot_fact_search` limit (it clamps larger values
    /// to 500); it applies its default of 100 when none is sent.
    static let limit = 500

    let filter = "provisional"
    let limit = FactReviewListArguments.limit
}
