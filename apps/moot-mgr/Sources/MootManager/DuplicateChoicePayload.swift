// DuplicateChoicePayload.swift
//
// One resolution choice of a duplicate group (`DuplicateResolutionChoice` in
// the Community contract). Every other key is dropped.

/// A choice's id and description.
struct DuplicateChoicePayload: Codable, Equatable, Sendable {
    let id: String
    let description: String
}
