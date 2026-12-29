import AriaMCPWire
import Foundation
import FactExtractionKit
import LocusKit

/// Explicit store-only fact filters. `sourceIDs` is a narrowing selector;
/// the concrete backend intersects it with receiver-authorized sources before
/// asking LocusKit to paginate or compute extraction coverage.
public struct AriaV2CanonicalFactQuery: Sendable, Equatable {
    public let catalogID: String
    public let shapeID: String?
    public let predicates: [String]
    public let assertionKinds: [KGAssertionKind]
    public let polarities: [KGFactPolarity]
    public let modalities: [KGFactModality]
    public let sourceStates: [FactSourceState]
    public let sourceIDs: [String]?
    public let cursor: String?
    public let subject: String?
    public let textQuery: String?
    public let object: String?
    public let predicate: String?
    public let limit: Int

    static func decode(_ decoder: AriaV2ArgumentDecoder, subject: String?, predicate: String?,
                       limit: Int, estateID: UUID?, textQuery: String? = nil, object: String? = nil) throws -> Self? {
        _ = estateID
        let keys = ["catalog_id", "shape_id", "predicates", "assertion_kinds", "polarities",
                    "modalities", "source_states", "source_ids", "cursor"]
        guard keys.contains(where: decoder.has) else { return nil }
        let catalog = try decoder.optionalString("catalog_id") ?? FactShapeCatalog.catalogID
        guard catalog == FactShapeCatalog.catalogID else {
            throw AriaV2InvalidArgument(path: "catalog_id", message: "Unknown canonical fact catalog.").jsonRPCError
        }
        let shape = try decoder.optionalString("shape_id")
        if let shape, FactShapeCatalog.shape(id: shape) == nil {
            throw AriaV2InvalidArgument(path: "shape_id", message: "Unknown canonical fact shape.").jsonRPCError
        }
        let predicates = try decodeStrings(decoder, key: "predicates")
            ?? (shape.flatMap { FactShapeCatalog.shape(id: $0)?.predicates }
                ?? FactShapeCatalog.shapes.flatMap(\.predicates))
        guard !predicates.isEmpty, predicates.allSatisfy({ FactShapeCatalog.shape(forPredicate: $0) != nil }) else {
            throw AriaV2InvalidArgument(path: "predicates", message: "Expected known canonical fact predicates.").jsonRPCError
        }
        let assertionNames = try decodeStrings(decoder, key: "assertion_kinds") ?? ["asserted"]
        let assertions = try assertionNames.map { name -> KGAssertionKind in
            switch name {
            case "asserted": .asserted
            case "inferred": .inferred
            case "hypothesized": .hypothesized
            case "contradicted": .contradicted
            default: throw AriaV2InvalidArgument(path: "assertion_kinds", message: "Unknown assertion kind '\(AriaV2InvalidArgument.echo(name))'.").jsonRPCError
            }
        }
        let polarityNames = try decodeStrings(decoder, key: "polarities") ?? ["positive"]
        let polarities = try polarityNames.map { value -> KGFactPolarity in
            guard let decoded = KGFactPolarity(rawValue: value) else {
                throw AriaV2InvalidArgument(path: "polarities", message: "Unknown fact polarity '\(AriaV2InvalidArgument.echo(value))'.").jsonRPCError
            }
            return decoded
        }
        let modalityNames = try decodeStrings(decoder, key: "modalities") ?? ["factual", "quoted"]
        let modalities = try modalityNames.map { value -> KGFactModality in
            guard let decoded = KGFactModality(rawValue: value) else {
                throw AriaV2InvalidArgument(path: "modalities", message: "Unknown fact modality '\(AriaV2InvalidArgument.echo(value))'.").jsonRPCError
            }
            return decoded
        }
        let stateNames = try decodeStrings(decoder, key: "source_states") ?? ["current"]
        let states = try stateNames.map { value -> FactSourceState in
            guard let decoded = FactSourceState(rawValue: value) else {
                throw AriaV2InvalidArgument(path: "source_states", message: "Unknown source state '\(AriaV2InvalidArgument.echo(value))'.").jsonRPCError
            }
            return decoded
        }
        let sourceIDs = try decodeStrings(decoder, key: "source_ids")
        let cursor = try AriaV2KnowledgeJournalRequest.optionalNonEmpty(decoder.optionalString("cursor"), path: "cursor")
        return Self(catalogID: catalog, shapeID: shape, predicates: Array(Set(predicates)).sorted(),
                    assertionKinds: Array(Set(assertions)), polarities: Array(Set(polarities)),
                    modalities: Array(Set(modalities)), sourceStates: Array(Set(states)),
                    sourceIDs: sourceIDs.map { Array(Set($0)).sorted() }, cursor: cursor,
                    subject: subject, textQuery: textQuery, object: object, predicate: predicate, limit: limit)
    }

    private static func decodeStrings(_ decoder: AriaV2ArgumentDecoder, key: String) throws -> [String]? {
        guard let value = decoder.arguments[key] else { return nil }
        guard let values = value.arrayValue else {
            throw AriaV2InvalidArgument(path: key, message: "Argument '\(key)' must be an array of strings.").jsonRPCError
        }
        let strings = try values.map { item -> String in
            guard let string = item.stringValue, !string.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty else {
                throw AriaV2InvalidArgument(path: key, message: "Argument '\(key)' must contain non-empty strings.").jsonRPCError
            }
            return string
        }
        return strings
    }
}
