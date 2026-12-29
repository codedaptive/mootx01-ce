// AriaV2OperationProjection.swift — an operation's output projection details.

import AriaMCPWire
import ServingLib

/// Projection details owned with the operation definition rather than inferred
/// from a runner's text response.
public struct AriaV2OperationProjection: Sendable, Equatable {
    public let outputSchema: JSONValue
    public let compactTextDescription: String

    public init(outputSchema: JSONValue, compactTextDescription: String) {
        self.outputSchema = outputSchema
        self.compactTextDescription = compactTextDescription
    }
}
