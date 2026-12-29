// ReviewItemPayload.swift
//
// One item of a review section (`ReviewItem` in the Community contract). Its
// subject and detail are record text. Every other key is dropped.

/// An item's id, subject and detail.
struct ReviewItemPayload: Codable, Equatable, Sendable {
    let id: String
    let subject: String
    let detail: String
}
