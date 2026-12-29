// TunnelReviewArguments.swift
//
// The arguments of `moot_review_tunnel` for `POST /api/lane/proposals/review`.

/// `{"tunnel_id", "decision"}`, from a checked `LaneReviewRequest`.
struct TunnelReviewArguments: Encodable, Sendable {
    let tunnelID: String
    let decision: String

    enum CodingKeys: String, CodingKey {
        case tunnelID = "tunnel_id"
        case decision
    }
}
