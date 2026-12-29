// AriaV2MigrationPlan.swift — one candidate plan of a migration run.

import AriaMCPWire
import Foundation
import ServingLib

public struct AriaV2MigrationPlan: Sendable, Equatable {
    public let name: String
    public let room: String
    public let latticeCode: String
    public let embeddingModelID: String
    public let sensitivity: String?

    /// `path` is the plan's JSONPath (`$.plans[i]`); every fault in the
    /// plan names its full path under it.
    init(value: JSONValue, path: String) throws {
        let decoder = try AriaV2ArgumentDecoder(value, allowedKeys: [
            "name", "room", "latticeCode", "embeddingModelID", "sensitivity",
        ], parentPath: path)
        name = try decoder.requireString("name")
        room = try decoder.requireString("room")
        latticeCode = try decoder.requireString("latticeCode")
        embeddingModelID = try decoder.requireString("embeddingModelID")
        sensitivity = try decoder.optionalString("sensitivity")
    }
}
