import AriaMCPWire
import ServingLib

/// Typed outcome supplied by a lower-kit adapter. `data` is constructed from
/// typed lower results, never extracted from rendered text or a v1 response.
/// A read's `data` and `compactText` are its reply. A write's `data` is the
/// server's whole outcome, which its confirmation builder
/// (`AriaV2DataMobilityConfirmation.reply`) turns into the reply data and text,
/// so a write leaves `compactText` empty.
public struct AriaV2DataMobilityOutcome: Sendable {
    public let data: JSONValue
    public let compactText: String
    public init(data: JSONValue, compactText: String = "") { self.data = data; self.compactText = compactText }
}
