import FactExtractionKit
import Foundation

extension TinyFactTemplateAdapter {
    /// Stable pure rendering entrypoint used by routing tests and the native
    /// generation adapter. Empty `shapeIDs` means explicit extract-all.
    public static func render(_ request: ShapedFactRequest) throws -> String {
        try render(catalogID: request.catalogID, shapeIDs: request.shapeIDs,
            sourceText: request.request.sourceText, attribution: request.attribution,
            sourceContext: request.sourceContext, languageHint: request.languageHint)
    }

    static func render(catalogID: String, shapeIDs: [String], sourceText: String,
                       attribution: String?, sourceContext: String?, languageHint: String?) throws -> String {
        guard catalogID == FactShapeCatalog.catalogID else {
            throw FactExtractionError.invalidRequest("unknown fact shape catalog")
        }
        let ids = shapeIDs.isEmpty ? FactShapeCatalog.shapes.map(\.id) : shapeIDs
        guard Set(ids).count == ids.count,
              ids.allSatisfy({ FactShapeCatalog.shape(id: $0) != nil }) else {
            throw FactExtractionError.invalidRequest("requested shape is absent or duplicated")
        }
        let predicates = ids.flatMap { FactShapeCatalog.shape(id: $0)?.predicates ?? [] }.sorted()
        let relations = Dictionary(uniqueKeysWithValues: predicates.map { predicate in
            let fields = NativeFactEvidence.fields(predicate)
            return (fields.topic, [[fields.subject: "", fields.value: ""]])
        })
        let schema = try JSONSerialization.data(withJSONObject: relations, options: [.sortedKeys, .prettyPrinted])
        let source = sourceText
        let context = [attribution.map { "Attribution: \($0)" },
                       sourceContext.map { "Context: \($0)" },
                       languageHint.map { "Language: \($0)" }].compactMap { $0 }.joined(separator: "\n")
        // NuExtract 1.5 is trained on this exact skeleton boundary. Catalog
        // identity and grounding rules are enforced by the adapter, not chat headings.
        let body = context.isEmpty ? source : context + "\n" + source
        return """
        <|input|>
        ### Template:
        \(String(decoding: schema, as: UTF8.self))
        ### Text:
        \(body)

        <|output|>
        """
    }
}
