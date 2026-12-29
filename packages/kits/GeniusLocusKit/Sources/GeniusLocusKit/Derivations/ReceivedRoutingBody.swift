import Foundation

/// The `qualified-routing-v3:` body, `[exclusions, selections]`: a received
/// document (`ReceivedJSON.Document.routingSelections`). Element 0 is a v2
/// reason or null; element 1 maps each template-selection receipt's work-key
/// digest to its coverage. An array of any other length is refused.
struct ReceivedRoutingBody: ReceivedDocument {
    static var receivedDocument: ReceivedJSON.Document { .routingSelections }
    let exclusions: String?
    let selections: [String: DerivationCoverage]
    init(exclusions: String?, selections: [String: DerivationCoverage]) {
        self.exclusions = exclusions; self.selections = selections
    }
    init(from decoder: any Decoder) throws {
        var elements = try decoder.unkeyedContainer()
        exclusions = try elements.decodeNil() ? nil : try elements.decode(String.self)
        selections = try elements.decode([String: DerivationCoverage].self)
        guard elements.isAtEnd else {
            throw DecodingError.dataCorruptedError(in: elements, debugDescription: "routing body has more than two elements")
        }
    }
}
