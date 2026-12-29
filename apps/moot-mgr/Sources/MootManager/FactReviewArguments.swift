// FactReviewArguments.swift
//
// The arguments of `moot_review_fact` for `POST /api/lane/facts/review`.

/// `{"fact_id", "decision"}`, from a checked `LaneReviewRequest`.
struct FactReviewArguments: Encodable, Sendable {
    let factID: String
    let decision: String

    enum CodingKeys: String, CodingKey {
        case factID = "fact_id"
        case decision
    }
}
