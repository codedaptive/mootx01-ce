// CommunityCaptureCoordinator+Destinations.swift
// Capture destination helpers: "wing/room" ids, titles and parsing.

import Foundation
import GeniusLocusKit
import LocusKit

extension CommunityCaptureCoordinator {

    // MARK: - Destination helpers

    /// Convert a `RoomSummary` (wing, name) to a `CaptureDestination`.
    ///
    /// id:     "{wing_lookup}/{room_lookup}" — normalized names, lowercase.
    /// title:  "{wing_display} {room_display}" — title-cased combination.
    /// detail: "{wing_display}" — the wing name provides context.
    func destinationFrom(wing wingName: String, room roomName: String) -> CaptureDestination {
        let wingLookup = Node.normalizeLookupName(wingName)
        let roomLookup = Node.normalizeLookupName(roomName)
        let id = "\(wingLookup)/\(roomLookup)"
        let title = titleCase("\(wingName) \(roomName)")
        let detail = titleCase(wingName)
        return CaptureDestination(id: id, title: title, detail: detail)
    }

    /// Build a destinations array from a list of room summaries.
    func destinations(from rooms: [RoomSummary]) -> [CaptureDestination] {
        rooms
            .map { destinationFrom(wing: $0.wing, room: $0.name) }
            .sorted { $0.id < $1.id }
    }

    /// Reconstruct a minimal CaptureDestination from a stored id alone.
    /// Used when a ledger entry references a destination that no longer exists.
    func destinationFromID(_ id: String) -> CaptureDestination {
        CaptureDestination(id: id, title: id, detail: "")
    }

    /// Parse a destination id of the form "wing/room" into its components.
    /// Returns ("", "") for ids that don't contain "/".
    func parseDestinationID(_ id: String) -> (wing: String, room: String) {
        let parts = id.split(separator: "/", maxSplits: 1)
        guard parts.count == 2 else { return ("", "") }
        return (String(parts[0]), String(parts[1]))
    }

    /// Title-case a string: capitalize the first letter of each whitespace-separated word.
    private func titleCase(_ s: String) -> String {
        s.split(separator: " ")
            .map { word -> String in
                guard let first = word.first else { return "" }
                return first.uppercased() + word.dropFirst().lowercased()
            }
            .joined(separator: " ")
    }
}
