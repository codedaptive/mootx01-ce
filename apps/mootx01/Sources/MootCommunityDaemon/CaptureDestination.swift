// CaptureDestination.swift
// A capture filing destination (CORE-04), byte-shape-exact from Contracts/community-1.1/contract.json.

/// A valid filing destination — a wing/room pair in the estate.
///
/// id = "wing/room" (using the normalized lookup names, lowercase).
/// title = wing display name + space + room display name (title-cased).
/// detail = wing display name (provides context for the room).
public struct CaptureDestination: Sendable, Equatable, Codable {
    /// Wire id: "wing/room" using normalized lookup names.
    public let id: String
    /// Human-readable title, e.g. "personal capture".
    public let title: String
    /// Human-readable detail (typically the wing name), e.g. "personal".
    public let detail: String

    public init(id: String, title: String, detail: String) {
        self.id = id
        self.title = title
        self.detail = detail
    }
}
