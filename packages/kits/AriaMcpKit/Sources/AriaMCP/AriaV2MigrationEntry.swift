// AriaV2MigrationEntry.swift — one corpus entry of a migration run.

import AriaMCPWire
import Foundation
import ServingLib

public struct AriaV2MigrationEntry: Sendable, Equatable {
    public let id: String
    public let content: String
    public let tags: [String]

    /// `path` is the entry's JSONPath (`$.entries[i]`); every fault in the
    /// entry names its full path under it.
    init(value: JSONValue, path: String) throws {
        let decoder = try AriaV2ArgumentDecoder(value, allowedKeys: ["id", "content", "tags"], parentPath: path)
        id = try decoder.requireString("id")
        content = try decoder.requireString("content")
        guard let rawTags = decoder.arguments["tags"] else { tags = []; return }
        guard let values = rawTags.arrayValue else {
            throw AriaV2InvalidArgument(path: decoder.path("tags"), message: "Argument 'tags' must be an array of strings.").jsonRPCError
        }
        tags = try values.enumerated().map { index, value in
            guard let tag = value.stringValue else {
                throw AriaV2InvalidArgument(path: decoder.path("tags[\(index)]"), message: "Each tag must be a string.").jsonRPCError
            }
            return tag
        }
    }
}
