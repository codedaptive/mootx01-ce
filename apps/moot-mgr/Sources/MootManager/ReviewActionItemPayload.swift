// ReviewActionItemPayload.swift
//
// One action a review session offers (`ReviewAction` in the Community
// contract). Its id is what `POST /api/lane/review/apply` and `/reverse` accept.
// Every other key is dropped.

/// An action's id, its expected effect, and whether it can be and may now be
/// reversed.
struct ReviewActionItemPayload: Codable, Equatable, Sendable {
    let id: String
    let expectedEffect: String
    let isReversible: Bool
    let reversalAvailable: Bool
}
