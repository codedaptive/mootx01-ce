import Foundation
import AriaMCPWire
import ServingLib

/// Typed `moot_help` input.  Intent and tool are mutually exclusive.
public struct AriaV2HelpRequest: Sendable, Equatable {
    public let intent: String?
    public let tool: String?

    public init(arguments: JSONValue) throws {
        let decoder = try AriaV2ArgumentDecoder(
            arguments,
            allowedKeys: ["intent", "tool"]
        )
        if decoder.has("intent") && decoder.has("tool") {
            _ = try decoder.requireExactlyOne(of: ["intent", "tool"])
        }
        self.intent = try decoder.optionalString("intent")
        self.tool = try decoder.optionalString("tool")
    }
}
