import Foundation

/// The `template-selection-v1:` body, `[catalog, templateIDs, scope]`: a
/// received document (`ReceivedJSON.Document.templateSelection`).
struct ReceivedTemplateSelection: ReceivedDocument {
    static var receivedDocument: ReceivedJSON.Document { .templateSelection }
    let catalogID: String
    let templateIDs: [String]
    let scope: SourceByteRange
    init(catalogID: String, templateIDs: [String], scope: SourceByteRange) {
        self.catalogID = catalogID; self.templateIDs = templateIDs; self.scope = scope
    }
    init(from decoder: any Decoder) throws {
        var elements = try decoder.unkeyedContainer()
        catalogID = try elements.decode(String.self)
        templateIDs = try elements.decode([String].self)
        scope = try elements.decode(SourceByteRange.self)
        guard elements.isAtEnd else {
            throw DecodingError.dataCorruptedError(in: elements, debugDescription: "template selection has more than three elements")
        }
    }
}
