import FactExtractionKit
import FactExtractionKitProviders
import Foundation
import Testing

/// Contract-only classifier outputs. These tests qualify routing behavior, not a model.
@Suite("P09 fact qualification routing")
struct P09FactQualificationTests {
    @Test("one P11 catalog supplies ordered classification labels and template predicates")
    func catalogAndLabels() throws {
        let f = try P09Fixture.load()
        let request = f.request()
        #expect(FactShapeCatalog.catalogID == f.catalogID)
        #expect(FactShapeCatalog.version == f.catalogVersion)
        #expect(FactShapeCatalog.digest == f.catalogDigest)
        #expect(FactShapeCatalog.shapes.map(\.id) == f.shapeIDs)
        #expect(request.labels.map(\.id) == f.shapeIDs)
        #expect(request.labels.map(\.text) == FactShapeCatalog.shapes.map(\.criterion))
        let row = try #require(f.cases.first { $0.id == "positive_reordered_labels" })
        let plan = FactQualificationRouter.plan(request: request, result: f.result(row, request), policy: f.policy(row))
        let routed = try #require(plan.extractionRequest)
        let predicates = routed.shapeIDs.flatMap { FactShapeCatalog.shape(id: $0)?.predicates ?? [] }
        #expect(routed.shapeIDs == f.selectedShapeIDs)
        #expect(predicates == f.selectedPredicates)
        #expect(routed.request == request.source.request)
        #expect(routed.sourceRevision == request.source.sourceRevision)
        #expect(routed.workBudget == request.source.workBudget)
    }

    @Test("the actual Tiny template follows selected shapes and full-catalog fallback")
    func renderedTemplates() throws {
        let f = try P09Fixture.load()
        let request = f.request()
        for caseID in ["positive_reordered_labels", "provider_failure_extracts_all"] {
            let row = try #require(f.cases.first { $0.id == caseID })
            let plan = FactQualificationRouter.plan(request: request, result: f.result(row, request), policy: f.policy(row))
            let routed = try #require(plan.extractionRequest)
            let rendered = try TinyFactTemplateAdapter.render(routed)
            #expect(rendered.hasPrefix("<|input|>\n### Template:\n"))
            let schema = try outputSchema(rendered)
            for records in schema.values {
                let skeleton = try #require((records as? [[String: String]])?.first)
                let hasOnlyEmptyFields = skeleton.values.allSatisfy { $0.isEmpty }
                #expect(hasOnlyEmptyFields, "Tiny 1.5 uses empty-string extraction fields")
                #expect(skeleton.count == 2)
            }
            let expected = caseID == "positive_reordered_labels" ? f.selectedPredicates
                : FactShapeCatalog.shapes.flatMap(\.predicates)
            #expect(Set(schema.keys) == Set(expected), "\(caseID)")
            #expect(rendered.hasSuffix(f.source.text + "\n\n<|output|>"))
        }
        let all = ShapedFactRequest(request: request.source.request, sourceRevision: request.source.sourceRevision,
            catalogID: request.source.catalogID, shapeIDs: [], languageHint: request.source.languageHint,
            attribution: request.source.attribution, sourceContext: request.source.sourceContext,
            workBudget: request.source.workBudget)
        let schema = try outputSchema(TinyFactTemplateAdapter.render(all))
        #expect(Set(schema.keys) == Set(FactShapeCatalog.shapes.flatMap(\.predicates)))
    }

    @Test("Tiny placeholders and omitted relations remain incomplete, never empty success")
    func unresolvedNativeFieldsRemainRejected() async throws {
        let fixture = try P09Fixture.load(), original = fixture.request().source
        let request = ShapedFactRequest(request: original.request, sourceRevision: original.sourceRevision,
            shapeIDs: ["birthday"], workBudget: original.workBudget)
        let spec = FactExtractorModelSpec(providerID: "fixture", modelID: "tiny", modelVersion: "fixture",
            schemaVersion: "typed-kgfacts-v1", extractorKind: .specializedModel,
            maximumInputCharacters: 12000, maximumFactsPerSource: 16)
        let omitted = TinyFactTemplateAdapter(spec: spec) { _, _ in "{}" }
        let missing = try await omitted.extractShaped(request)
        #expect(missing.coverage.complete)
        #expect(missing.coverage.coveredSpansByShape["birthday"] == request.request.eligibleSourceSpans)
        #expect(missing.rejectedReasons == ["missing_relation:birthday_on"])
        let placeholder = TinyFactTemplateAdapter(spec: spec) { _, _ in
            #"{"birthday_on":[{"subject":"","object":"","evidence":"","assertionKind":"","polarity":"","modality":"","attribution":""}]}"#
        }
        let rejected = try await placeholder.extractShaped(request)
        #expect(rejected.outcome == .rejected)
        #expect(rejected.rejectedReasons == ["missing_required_verbatim_field"])
        let empty = TinyFactTemplateAdapter(spec: spec) { _, _ in #"{"birthday_on":[]}"# }
        let complete = try await empty.extractShaped(request)
        #expect(complete.outcome == .completeEmpty && complete.coverage.complete)
        let unknown = TinyFactTemplateAdapter(spec: spec) { _, _ in #"{"invented":[]}"# }
        await #expect(throws: FactExtractionError.self) { try await unknown.extractShaped(request) }
    }

    private func outputSchema(_ rendered: String) throws -> [String: Any] {
        let start = try #require(rendered.range(of: "### Template:\n"))
        let end = try #require(rendered.range(of: "\n### Text:", range: start.upperBound..<rendered.endIndex))
        let bytes = Data(rendered[start.upperBound..<end.lowerBound].utf8)
        let native = try #require(JSONSerialization.jsonObject(with: bytes) as? [String: Any])
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance/native_fact_values_v2.json")
        let fixture = try #require(JSONSerialization.jsonObject(with: Data(contentsOf: url)) as? [String: Any])
        let aliases = try #require(fixture["topicAliases"] as? [String: String])
        let canonical = Dictionary(uniqueKeysWithValues: aliases.map { ($0.value, $0.key) })
        return Dictionary(uniqueKeysWithValues: native.map { (canonical[$0.key] ?? $0.key, $0.value) })
    }

    @Test("shadow, approved negatives and fallback use the fixed 23-case routing oracle")
    func routingFixture() throws {
        let f = try P09Fixture.load()
        #expect(f.cases.count == 23)
        for row in f.cases {
            let request = f.request(language: row.language)
            let plan = FactQualificationRouter.plan(request: request, result: f.result(row, request), policy: f.policy(row))
            #expect(plan.disposition.rawValue == row.expectedDisposition, "\(row.id)")
            #expect(plan.coverageComplete == row.expectedCoverageComplete, "\(row.id)")
            if row.expectedRoute == "none" {
                #expect(plan.extractionRequest == nil, "\(row.id)")
                #expect(plan.disposition.rawValue == "negative")
                #expect(FactExtractionOutcome(rawValue: plan.disposition.rawValue) == nil)
            } else {
                let routed = try #require(plan.extractionRequest)
                #expect(routed.shapeIDs == (row.expectedRoute == "selected" ? f.selectedShapeIDs : f.shapeIDs), "\(row.id)")
                #expect(routed.request == request.source.request)
                #expect(routed.sourceRevision == request.source.sourceRevision)
            }
        }
    }

    @Test("input identity is stable and binds source, context, catalog, package and task recipe")
    func identities() throws {
        let f = try P09Fixture.load()
        let identity = f.request().inputIdentity
        #expect(!identity.isEmpty)
        #expect(identity == f.request().inputIdentity)
        let changed = [
            f.request(sourceDigest: String(repeating: "d", count: 64)),
            f.request(contextRevision: "8"),
            f.request(language: "fr"),
            f.request(packageID: String(repeating: "b", count: 64)),
            f.request(providerRecipe: "p09-test-classifier-v2"),
            f.request(taskRecipe: "fact-qualification-refinement-v1"),
            f.request(catalogVersion: f.catalogVersion + 1),
            f.request(catalogDigest: String(repeating: "c", count: 64)),
        ]
        #expect(changed.allSatisfy { $0.inputIdentity != identity })
        #expect(Set(changed.map(\.inputIdentity)).count == changed.count)
    }

    @Test("invalid model scores cannot turn into a negative skip")
    func malformedScores() throws {
        let f = try P09Fixture.load()
        let request = f.request()
        let row = try #require(f.cases.first { $0.id == "qualified_full_negative" })
        for invalid in [Double.nan, Double.infinity, -0.01, 1.01] {
            let scores = f.shapeIDs.enumerated().map {
                FactQualificationScore(shapeID: $0.element, score: $0.offset == 0 ? invalid : 0.05)
            }
            let result = f.makeResult(request, row: row, scores: scores)
            let plan = FactQualificationRouter.plan(request: request, result: .success(result), policy: f.policy(row))
            #expect(plan.extractionRequest?.shapeIDs == f.shapeIDs)
            #expect(plan.disposition.rawValue != "negative")
            #expect(!plan.coverageComplete)
        }
    }
}
