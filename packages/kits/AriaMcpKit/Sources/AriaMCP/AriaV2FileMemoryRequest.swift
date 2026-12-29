// The strict decoded request of `moot_file_memory`.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire
import ServingLib

public struct AriaV2FileMemoryRequest: Sendable, Equatable {
    public let content: String
    public let subject: String
    public let location: String
    public let wing: String?
    public let sensitivity: AriaV2MemorySensitivity
    /// True when the caller sent no `sensitivity`: the tier is then the server's default, and
    /// the reply reports it.
    public let sensitivityOmitted: Bool
    public let exportability: AriaV2MemoryExportability
    public let kind: AriaV2MemoryKind
    public let eventTime: Date?
    public let impatient: Bool
    public let estateID: UUID?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: [
            "content", "subject", "location", "wing", "sensitivity", "exportability",
            "kind", "event_time", "impatient", "estate_id",
        ])
        content = try Self.nonEmpty(decoder.requireString("content"), path: "content")
        subject = try Self.subject(decoder.requireString("subject"))
        location = try Self.nonEmpty(decoder.requireString("location"), path: "location")
        wing = try decoder.optionalString("wing")
        let sentSensitivity = try decoder.optionalString("sensitivity")
        sensitivityOmitted = sentSensitivity == nil
        sensitivity = try Self.enumValue(
            sentSensitivity ?? AriaV2MemorySensitivity.normal.rawValue,
            path: "sensitivity", type: AriaV2MemorySensitivity.self)
        exportability = try Self.enumValue(
            try decoder.optionalString("exportability") ?? AriaV2MemoryExportability.private.rawValue,
            path: "exportability", type: AriaV2MemoryExportability.self)
        kind = try Self.enumValue(
            try decoder.optionalString("kind") ?? AriaV2MemoryKind.prose.rawValue,
            path: "kind", type: AriaV2MemoryKind.self)
        eventTime = try Self.date(try decoder.optionalString("event_time"), path: "event_time")
        impatient = try decoder.optionalBoolean("impatient") ?? false
        estateID = try decoder.optionalUUID("estate_id")
    }
}
