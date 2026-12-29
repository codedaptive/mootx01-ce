// LaneReviewRequest.swift
//
// The body of `POST /api/lane/facts/review` and `POST /api/lane/proposals/review`:
// one record id and one decision.

import Foundation

/// `{"id", "decision"}`, checked before any lane call.
struct LaneReviewRequest: Equatable, Sendable {
    /// The record's UUID, lowercased.
    let id: String
    let decision: String

    /// Nil unless `body` is a JSON object with exactly the keys `id` and
    /// `decision`, both strings, `id` a UUID and `decision` one of `decisions`.
    init?(body: Data, decisions: Set<String>) {
        guard let object = try? JSONSerialization.jsonObject(with: body) as? [String: Any],
              Set(object.keys) == ["id", "decision"],
              let raw = object["id"] as? String, let uuid = UUID(uuidString: raw),
              let decision = object["decision"] as? String, decisions.contains(decision)
        else { return nil }
        id = uuid.uuidString.lowercased()
        self.decision = decision
    }
}
