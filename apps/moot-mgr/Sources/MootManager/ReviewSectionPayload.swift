// ReviewSectionPayload.swift
//
// One section of a review session (`ReviewSection` in the Community contract).
// Every other key is dropped.

/// A section's id, title and items.
struct ReviewSectionPayload: Codable, Equatable, Sendable {
    let id: String
    let title: String
    let items: [ReviewItemPayload]
}
