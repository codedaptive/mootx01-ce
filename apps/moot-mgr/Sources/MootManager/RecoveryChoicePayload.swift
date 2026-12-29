// RecoveryChoicePayload.swift
//
// One recovery choice the daemon offers for a `missingKey` or `corrupt` estate
// (`RecoveryChoice` in the Community contract). Its `id` is the only value
// `POST /api/lane/estate/recover` accepts, while the latest estate read offers
// it. Every other key is dropped.

/// A recovery choice: its id, what the page shows, and whether it loses data.
struct RecoveryChoicePayload: Codable, Equatable, Sendable {
    let id: String
    let title: String
    let consequence: String
    let isDestructive: Bool
}
