// The strict decoded request of `moot_memory_get`.

import Foundation
import CognitionKit
import ContextDistillLib
import GeniusLocusKit
import LocusKit
import AriaMCPWire
import ServingLib

public struct AriaV2MemoryGetRequest: Sendable, Equatable {
    public static let maximumIDs = 50

    public let memoryIDs: [UUID]
    public let depth: AriaV2MemoryDepth
    public let estateID: UUID?

    public init(memoryIDs: [UUID], depth: AriaV2MemoryDepth, estateID: UUID?) {
        self.memoryIDs = memoryIDs
        self.depth = depth
        self.estateID = estateID
    }

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(arguments, allowedKeys: ["memory_id", "memory_ids", "depth", "estate_id"])
        let selected = try decoder.requireExactlyOne(of: ["memory_id", "memory_ids"])
        if selected == "memory_id" {
            memoryIDs = [try decoder.requireUUID("memory_id")]
        } else {
            guard let values = decoder.arguments["memory_ids"]?.arrayValue, !values.isEmpty else {
                throw AriaV2FileMemoryRequest.invalid(path: "memory_ids", message: "Argument 'memory_ids' must be a non-empty UUID array.")
            }
            guard values.count <= Self.maximumIDs else {
                throw AriaV2FileMemoryRequest.invalid(path: "memory_ids", message: "Argument 'memory_ids' may contain at most \(Self.maximumIDs) UUIDs.")
            }
            memoryIDs = try values.enumerated().map { index, value in
                guard let raw = value.stringValue, let id = UUID(uuidString: raw) else {
                    throw AriaV2FileMemoryRequest.invalid(path: "memory_ids[\(index)]", message: "Argument 'memory_ids[\(index)]' must be a UUID.")
                }
                return id
            }
            guard Set(memoryIDs).count == memoryIDs.count else {
                throw AriaV2FileMemoryRequest.invalid(path: "memory_ids", message: "Argument 'memory_ids' must not contain duplicates.")
            }
        }
        depth = try AriaV2FileMemoryRequest.enumValue(
            try decoder.optionalString("depth") ?? AriaV2MemoryDepth.full.rawValue,
            path: "depth", type: AriaV2MemoryDepth.self)
        estateID = try decoder.optionalUUID("estate_id")
    }
}
