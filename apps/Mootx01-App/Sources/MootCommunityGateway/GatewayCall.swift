import AriaMCPWire
import ServingLib
import Foundation

/// A daemon call's complete wire record, retained for truthful Community UI
/// status and strict structured-response decoding.
public struct GatewayCall: Sendable {
    public let requestJSON: String
    public let responseJSON: String
    public let text: String
    public let structured: JSONValue?
    public let isError: Bool
    public let failureDisposition: GatewayCallFailureDisposition

    public init(
        requestJSON: String,
        responseJSON: String,
        text: String,
        structured: JSONValue?,
        isError: Bool,
        failureDisposition: GatewayCallFailureDisposition = .none
    ) {
        self.requestJSON = requestJSON
        self.responseJSON = responseJSON
        self.text = text
        self.structured = structured
        self.isError = isError
        self.failureDisposition = failureDisposition
    }
}
