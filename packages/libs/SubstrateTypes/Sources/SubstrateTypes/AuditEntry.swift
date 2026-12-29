// AuditEntry.swift

import Foundation

/// One immutable entry in the audit log.
///
/// `id` is supplied by the writer and is not computed here. The
/// intended derivation is SHA-256 over the wire encoding of (hlc,
/// verb, rowID, fieldPath, beforeValue, afterValue, originRowID), so
/// two replicas producing the same logical mutation produce the same
/// id and the G-Set deduplicates them. The memberwise initializer
/// traps unless the length is 32 bytes; decoding throws
/// `DecodingError.dataCorrupted` for any other length. Neither
/// initializer recomputes the hash.
public struct AuditEntry: Hashable, Sendable, Codable {
    /// Content hash, 32 bytes. Supplied by the writer.
    public let id: [UInt8]                       // 32-byte content hash
    /// Hybrid logical clock stamp, the primary ordering key before the entry id.
    public let hlc: HLC
    /// Mutation kind. See `AuditVerb`.
    public let verb: AuditVerb
    /// Row the entry mutates.
    public let rowID: UUID
    /// Dotted path of the mutated field.
    public let fieldPath: String                 // e.g. "adjective.state"
    /// Value before the mutation. Nil at a capture boundary.
    public let beforeValue: AuditValue?          // nil at capture boundaries
    /// Value after the mutation. Nil at a retract boundary.
    public let afterValue: AuditValue?           // nil at retract boundaries
    /// Row that caused this mutation, for derived mutations. Otherwise nil.
    public let originRowID: UUID?                // for derived mutations

    /// Creates an entry. Traps unless `id` is exactly 32 bytes.
    public init(id: [UInt8], hlc: HLC, verb: AuditVerb,
                rowID: UUID, fieldPath: String,
                beforeValue: AuditValue?, afterValue: AuditValue?,
                originRowID: UUID? = nil) {
        precondition(id.count == 32, "audit id must be 32-byte SHA-256")
        self.id = id
        self.hlc = hlc
        self.verb = verb
        self.rowID = rowID
        self.fieldPath = fieldPath
        self.beforeValue = beforeValue
        self.afterValue = afterValue
        self.originRowID = originRowID
    }

    private enum CodingKeys: String, CodingKey {
        case id, hlc, verb, rowID, fieldPath, beforeValue, afterValue, originRowID
    }

    /// Decodes an exactly 32-byte id and UUID fields as exactly 36 ASCII bytes in
    /// 8-4-4-4-12 form, accepting either hex case. Invalid lengths or UUID strings
    /// throw `DecodingError.dataCorrupted`; missing or null `originRowID` decodes as nil.
    public init(from decoder: Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        id = try container.decode([UInt8].self, forKey: .id)
        guard id.count == 32 else {
            throw DecodingError.dataCorruptedError(
                forKey: .id, in: container,
                debugDescription: "Expected a 32-byte SHA-256 audit id")
        }
        hlc = try container.decode(HLC.self, forKey: .hlc)
        verb = try container.decode(AuditVerb.self, forKey: .verb)
        let rowString = try container.decode(String.self, forKey: .rowID)
        guard let row = SnapshotId(uuidString: rowString) else {
            throw DecodingError.dataCorruptedError(
                forKey: .rowID, in: container,
                debugDescription: "Expected a 36-byte ASCII UUID in 8-4-4-4-12 form")
        }
        rowID = row.uuid
        fieldPath = try container.decode(String.self, forKey: .fieldPath)
        beforeValue = try container.decodeIfPresent(AuditValue.self, forKey: .beforeValue)
        afterValue = try container.decodeIfPresent(AuditValue.self, forKey: .afterValue)
        if let originString = try container.decodeIfPresent(String.self, forKey: .originRowID) {
            guard let origin = SnapshotId(uuidString: originString) else {
                throw DecodingError.dataCorruptedError(
                    forKey: .originRowID, in: container,
                    debugDescription: "Expected a 36-byte ASCII UUID in 8-4-4-4-12 form")
            }
            originRowID = origin.uuid
        } else {
            originRowID = nil
        }
    }
}
