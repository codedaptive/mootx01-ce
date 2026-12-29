// AriaV2OperationHelp.swift — an operation's help metadata.

import AriaMCPWire
import ServingLib

/// Help metadata owned with a callable operation.
public struct AriaV2OperationHelp: Sendable, Equatable {
    public let description: String
    public let intents: [String]
    public let example: JSONValue?
    public let prerequisites: [String]

    public init(
        description: String,
        intents: [String] = [],
        example: JSONValue? = nil,
        prerequisites: [String] = []
    ) {
        self.description = description
        self.intents = intents
        self.example = example
        self.prerequisites = prerequisites
    }
}
