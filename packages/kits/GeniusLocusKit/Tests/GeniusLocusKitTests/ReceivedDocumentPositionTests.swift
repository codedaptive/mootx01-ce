import FactExtractionKit
import Foundation
import LatticeLib
import LocusKit
import Testing
@testable import GeniusLocusKit

/// The positions of every received document are complete. Each document's lists equal the fields found by
/// reflecting a fully populated sample of its type, nested types included:
/// `ReceivedJSON.dictionaryPositions` its dictionary fields,
/// `ReceivedJSON.integerPositions` its integer fields,
/// `ReceivedJSON.numberPositions` its real-number and date fields, and
/// `ReceivedJSON.identifierPositions` plus `ReceivedJSON.textPositions` its
/// string fields (string enums included), with no path in both. A Bool is
/// none of these and is not scanned. A field added to a received type fails
/// this test until it is classified. Rust twin:
/// `received_json::received_document_position_tests`.
@Suite("Received document dictionary positions")
struct ReceivedDocumentPositionTests {
    /// Property names whose wire key differs, on the path to a dictionary.
    /// A dictionary added under another renamed property needs its wire key
    /// here, or the derived path will not match the list.
    private static let wireKey = ["templatePayload": "template_payload"]

    /// The received types written as a JSON array, not an object (the two
    /// `coverage.reason` bodies, 2S21i): each property is the element at its
    /// index, as Rust's tuples are.
    private static let arrayElements: [String: [String: Int]] = [
        "ReceivedRoutingBody": ["exclusions": 0, "selections": 1],
        "ReceivedTemplateSelection": ["catalogID": 0, "templateIDs": 1, "scope": 2],
    ]

    /// The step for property `label` of a value of type `typeName`.
    private static func step(_ typeName: String, _ label: String, renamed: [String: String]) -> ReceivedJSON.Step {
        if let index = arrayElements[typeName]?[label] { return .index(index) }
        return .key(renamed[label] ?? label)
    }

    /// Positions a document leaves unlisted on purpose. The routing body's
    /// element 0 is a v2 reason or null (no exclusions), so it is neither an
    /// identifier nor text; the grammar parse checks it. Rust leaves it out
    /// of its lists the same way.
    private static func unlisted(_ document: ReceivedJSON.Document) -> Set<[ReceivedJSON.Step]> {
        document == .routingSelections ? [[.index(0)]] : []
    }

    /// The dictionary paths in `value`, as wire keys. A dictionary's values
    /// are walked under `anyKey`; an optional that is nil is flagged when its
    /// type is a dictionary, so a nil dictionary field is still found.
    private static func dictionaryPaths(_ value: Any, at path: [ReceivedJSON.Step]) -> Set<[ReceivedJSON.Step]> {
        let mirror = Mirror(reflecting: value)
        switch mirror.displayStyle {
        case .optional:
            return mirror.children.first.map { dictionaryPaths($0.value, at: path) } ?? []
        case .dictionary:
            var found: Set<[ReceivedJSON.Step]> = [path]
            for entry in mirror.children {
                // Each child is a (key, value) tuple.
                if let element = Mirror(reflecting: entry.value).children.dropFirst().first {
                    found.formUnion(dictionaryPaths(element.value, at: path + [.anyKey]))
                }
            }
            return found
        case .collection:
            return mirror.children.enumerated().reduce(into: []) { found, element in
                found.formUnion(dictionaryPaths(element.element.value, at: path + [.index(element.offset)]))
            }
        case .struct, .class:
            let typeName = String(describing: type(of: value))
            return mirror.children.reduce(into: []) { found, child in
                guard let label = child.label else { return }
                let step = Self.step(typeName, label, renamed: wireKey)
                if String(describing: type(of: child.value)).hasPrefix("Optional<Dictionary<") {
                    found.insert(path + [step])
                }
                found.formUnion(dictionaryPaths(child.value, at: path + [step]))
            }
        default:
            return []
        }
    }

    private static let fact = """
        {"addedBy":"fact-extractor","adjectiveBitmap":0,"evidenceEnd":18,"evidenceEndUTF8Byte":18,\
        "evidenceQuote":"Ada lives in Paris","evidenceStart":0,"evidenceStartUTF8Byte":0,\
        "extractionSchemaVersion":"kgfact-extraction-v1","extractorModelID":"model","extractorModelVersion":"1",\
        "extractorProviderID":"provider","filedAt":0,"foreignRecordID":"","foreignSourceKey":"","id":"fact",\
        "object":"Paris","operationalBitmap":0,"predicate":"lives_in","provenanceBitmap":0,\
        "searchProjection":"Ada lives_in Paris","searchProjectionVersion":"1","sourceDigest":"digest",\
        "sourceDrawerID":"source","subject":"Ada","templateBitmap":1}
        """

    /// Every optional of `CanonicalFactValue` and its nested types is set.
    private static let canonicalFacts = """
        {"canonicalValues":{"fact":{"assertion_kind":"asserted","attribution":"Ada","catalog_digest":"digest",\
        "catalog_id":"catalog","modality":"factual","normalized_value":"paris","payload_version":1,\
        "polarity":"positive","predicate_id":"lives_in","shape_id":"shape","temporal_precision":"day",\
        "sourceAttributionProof":{"evidenceSpan":{"end":18,"endUtf8Byte":18,"start":0,"startUtf8Byte":0},\
        "headerSpan":{"end":3,"endUtf8Byte":3,"start":0,"startUtf8Byte":0},"sourceDigest":"digest","speaker":"Ada"},\
        "template_payload":{"bit":1,"confidence":0.5,"conversationDate":"2026-10-05","fields":{"city":"Paris"},\
        "finder_confidence":0.5,"libraryDigest":"library","parent":"parent","sourceRowID":"row","speaker":"Ada",\
        "template":"template","variant":"variant"},"value_type":"text"}},"facts":[\(fact)]}
        """

    private static func sample(_ document: ReceivedJSON.Document) throws -> Any {
        switch document {
        case .envelope:
            let revision = SourceRevision(estateID: "estate", sourceID: "source", contentDigest: "content",
                                          contextRevision: "content-kind:0")
            return try DerivationResult(workKey: WorkKey(sourceRevision: revision, taskID: "task",
                    semanticRecipeID: "recipe", catalogID: "catalog", targetPolicyRevision: "policy"),
                producerDeviceID: "peer", packageID: "package", providerRecipeID: "recipe", qualityProfileID: "profile",
                outcome: .partial,
                coverage: DerivationCoverage(requestedShapeIDs: ["shape"], coveredRangesByShape: ["shape": [.init(start: 0, end: 1)]],
                                             omittedRanges: [.init(start: 1, end: 2)], complete: false, reason: "reason"),
                artifactRefs: [DerivationArtifactRef(artifactID: "facts-v1", kind: "kg-facts.v1", digest: "digest", byteCount: 1)],
                createdAt: 0)
        case .facts:
            return try JSONDecoder().decode([KGFact].self, from: Data("[\(fact)]".utf8))
        case .canonicalFacts:
            return try JSONDecoder().decode(ReceivedCanonicalFacts.self, from: Data(canonicalFacts.utf8))
        case .latticeScore:
            return LatticeScoreResult(sourceRevision: "revision", packageID: "package", providerRecipeID: "recipe",
                catalogID: "catalog", policyProfileID: "profile", scores: [.init(code: "a", rawScore: 0.5, scoreKind: .sigmoid)],
                coverage: .init(requestedLabels: 1, coveredLabelIDs: ["a"], inputTruncated: false), disposition: .scored)
        case .routingSelections:
            return ReceivedRoutingBody(exclusions: "reason", selections: ["digest": DerivationCoverage(
                requestedShapeIDs: ["shape"], coveredRangesByShape: ["shape": [.init(start: 0, end: 1)]],
                omittedRanges: [.init(start: 1, end: 2)], complete: true, reason: "reason")])
        case .templateSelection:
            return ReceivedTemplateSelection(catalogID: "catalog", templateIDs: ["template"], scope: .init(start: 0, end: 1))
        }
    }

    @Test("each received document's listed positions are exactly its types' dictionary fields", arguments: ReceivedJSON.Document.allCases)
    func thePositionListIsComplete(_ document: ReceivedJSON.Document) throws {
        // A dictionary inside an array element is found at that element's
        // index, which no listed position names, so it fails here too.
        let found = Self.dictionaryPaths(try Self.sample(document), at: [])
        #expect(found == Set(ReceivedJSON.dictionaryPositions(document)))
    }

    /// Property names whose wire key differs, per type (the types' private
    /// `CodingKeys`). `catalogID` alone has three spellings.
    private static let wireKeys: [String: [String: String]] = [
        "DerivationResult": ["resultID": "resultId", "producerDeviceID": "producerDeviceId", "packageID": "packageId",
                             "providerRecipeID": "providerRecipeId", "qualityProfileID": "qualityProfileId"],
        "WorkKey": ["taskID": "taskId", "semanticRecipeID": "semanticRecipeId", "catalogID": "catalogId"],
        "SourceRevision": ["estateID": "estateId", "sourceID": "sourceId"],
        "DerivationArtifactRef": ["artifactID": "artifactId"],
        "DerivationCoverage": ["requestedShapeIDs": "requestedShapeIds"],
        "CanonicalFactValue": ["catalogID": "catalog_id", "catalogDigest": "catalog_digest", "shapeID": "shape_id",
                               "predicateID": "predicate_id", "valueType": "value_type", "normalizedValue": "normalized_value",
                               "temporalPrecision": "temporal_precision", "assertionKind": "assertion_kind",
                               "payloadVersion": "payload_version", "templatePayload": "template_payload"],
        "FactTemplatePayload": ["finderConfidence": "finder_confidence"],
        "FactSourceSpan": ["startUTF8Byte": "startUtf8Byte", "endUTF8Byte": "endUtf8Byte"],
    ]

    /// The leaf fields found by reflection, as wire paths. A nil optional is
    /// `unresolved`: the sample must set every optional so its type is seen.
    private struct Leaves {
        var strings: Set<[ReceivedJSON.Step]> = []
        var integers: Set<[ReceivedJSON.Step]> = []
        var numbers: Set<[ReceivedJSON.Step]> = []
        var unresolved: Set<[ReceivedJSON.Step]> = []
    }

    /// Walks `value`: a string or string enum is a string leaf, a binary
    /// integer an integer leaf, a real number or a date (a number on the
    /// wire) a number leaf; a Bool is none of these.
    /// Dictionary values are walked under `anyKey`, array elements under
    /// `anyIndex`.
    private static func leaves(_ value: Any, at path: [ReceivedJSON.Step], into found: inout Leaves) {
        if value is Bool { return }
        if value is Date || value is Double { found.numbers.insert(path); return }
        if value is String { found.strings.insert(path); return }
        if value is any BinaryInteger { found.integers.insert(path); return }
        let mirror = Mirror(reflecting: value)
        switch mirror.displayStyle {
        case .optional:
            if let some = mirror.children.first { leaves(some.value, at: path, into: &found) } else { found.unresolved.insert(path) }
        case .enum:
            if (value as? any RawRepresentable)?.rawValue is String { found.strings.insert(path) } else { found.unresolved.insert(path) }
        case .dictionary:
            for entry in mirror.children {
                if let element = Mirror(reflecting: entry.value).children.dropFirst().first {
                    leaves(element.value, at: path + [.anyKey], into: &found)
                }
            }
        case .collection:
            for element in mirror.children { leaves(element.value, at: path + [.anyIndex], into: &found) }
        case .struct, .class:
            let typeName = String(describing: type(of: value))
            let renamed = wireKeys[typeName] ?? [:]
            for child in mirror.children {
                guard let label = child.label else { continue }
                leaves(child.value, at: path + [step(typeName, label, renamed: renamed)], into: &found)
            }
        default:
            found.unresolved.insert(path)
        }
    }

    @Test("each received document's identifier, text, integer and number fields are exactly its lists", arguments: ReceivedJSON.Document.allCases)
    func theStringIntegerAndNumberListsAreComplete(_ document: ReceivedJSON.Document) throws {
        var found = Leaves()
        Self.leaves(try Self.sample(document), at: [], into: &found)
        #expect(found.unresolved.isEmpty, "\(found.unresolved)")
        #expect(found.integers == Set(ReceivedJSON.integerPositions(document)))
        #expect(found.numbers == Set(ReceivedJSON.numberPositions(document)))
        let identifiers = Set(ReceivedJSON.identifierPositions(document))
        let texts = Set(ReceivedJSON.textPositions(document))
        #expect(identifiers.isDisjoint(with: texts))
        #expect(found.strings.subtracting(Self.unlisted(document)) == identifiers.union(texts))
    }

    /// The reflection finds a dictionary in a nil optional and a dictionary
    /// nested in another's values, so the completeness check is not vacuous.
    @Test("the reflection finds nested and nil dictionaries")
    func theReflectionFindsDictionaries() {
        struct Inner { let map: [String: Int] }
        struct Outer { let maps: [String: Inner]; let absent: [String: String]? }
        let found = Self.dictionaryPaths(Outer(maps: ["a": Inner(map: [:])], absent: nil), at: [])
        #expect(found == [[.key("maps")], [.key("maps"), .anyKey, .key("map")], [.key("absent")]])
    }
}
