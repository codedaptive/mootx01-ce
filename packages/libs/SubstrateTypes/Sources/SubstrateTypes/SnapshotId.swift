// SnapshotId.swift
//
// Typed UUID wrapper for snapshot identifiers under the node-tree model.
// Each snapshot in the snapshot registry carries a unique
// SnapshotId that distinguishes it from drawer IDs, node IDs,
// and estate IDs at the type level.

import Foundation

/// Unique identifier for a point-in-time snapshot of an estate.
///
/// SnapshotId is a UUID wrapper that prevents accidental
/// substitution of drawer, node, or estate identifiers where
/// a snapshot identifier is expected.
public struct SnapshotId: Hashable, Sendable, Codable, CustomStringConvertible {

    /// The underlying UUID value.
    public let uuid: UUID

    /// Creates a SnapshotId from a UUID.
    public init(_ uuid: UUID) {
        self.uuid = uuid
    }

    /// Creates a new random SnapshotId.
    public init() {
        self.uuid = UUID()
    }

    /// Creates a SnapshotId from exactly 36 ASCII bytes in 8-4-4-4-12 form.
    /// Hex digits accept either case; dashes must be at offsets 8, 13, 18, 23.
    public init?(uuidString: String) {
        let bytes = Array(uuidString.utf8)
        guard bytes.count == 36, bytes.enumerated().allSatisfy({ offset, byte in
            switch offset {
            case 8, 13, 18, 23: return byte == 45
            default: return (48...57).contains(byte) || (65...70).contains(byte) || (97...102).contains(byte)
            }
        }), let uuid = UUID(uuidString: uuidString) else { return nil }
        self.uuid = uuid
    }

    /// The UUID string representation.
    public var uuidString: String { uuid.uuidString }

    /// Same text as `uuidString`, used for printing and logging.
    public var description: String { uuid.uuidString }

    // MARK: - Codable

    /// Decodes the 36-byte ASCII 8-4-4-4-12 UUID form accepted by `init(uuidString:)`.
    /// Throws `SnapshotIdError.invalidUUID` for any other form.
    public init(from decoder: Decoder) throws {
        let container = try decoder.singleValueContainer()
        let string = try container.decode(String.self)
        guard let snapshot = SnapshotId(uuidString: string) else {
            throw SnapshotIdError.invalidUUID(string)
        }
        self = snapshot
    }

    /// Encodes as a single UUID string.
    public func encode(to encoder: Encoder) throws {
        var container = encoder.singleValueContainer()
        try container.encode(uuid.uuidString)
    }
}

/// Errors for SnapshotId construction from external input.
public enum SnapshotIdError: Error, Sendable {
    /// The input was not a 36-byte ASCII 8-4-4-4-12 UUID. Carries the rejected input.
    case invalidUUID(String)
}
