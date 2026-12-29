import AriaMCPWire

import Foundation
import ServingLib

extension ToolProjection {
    // MARK: - Schema helpers

    /// Inject an optional `estateID` property into an object schema.
    /// Never required — omitting it targets the default estate.
    static func withEstateID(_ schema: JSONValue) -> JSONValue {
        guard case .object(var object) = schema,
              case .object(var properties)? = object["properties"] else {
            return schema
        }
        properties["estateID"] = stringSchema(
            "Optional UUID of the open estate to target. Omit for the default estate."
        )
        object["properties"] = .object(properties)
        return .object(object)
    }

    static func objectSchema(
        properties: [String: JSONValue],
        required: [String]
    ) -> JSONValue {
        var schema: [String: JSONValue] = [
            "type": .string("object"),
            "properties": .object(properties),
        ]
        if !required.isEmpty {
            schema["required"] = .array(required.map { .string($0) })
        }
        return .object(schema)
    }

    static func stringSchema(_ description: String) -> JSONValue {
        .object([
            "type": .string("string"),
            "description": .string(description),
        ])
    }

    static func integerSchema(_ description: String) -> JSONValue {
        .object([
            "type": .string("integer"),
            "description": .string(description),
        ])
    }
}
