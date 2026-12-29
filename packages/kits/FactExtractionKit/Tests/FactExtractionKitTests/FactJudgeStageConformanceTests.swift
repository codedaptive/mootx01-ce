import Foundation
import Testing
import FactExtractionKit
import FactExtractionKitProviders
import FactExtractionKitTestSupport

/// Shared judge stage vectors, run by both ports (Rust:
/// `rust-providers/tests/fact_judge_stage_conformance_tests.rs`). The file's
/// `description` states how a package and an extraction are built.
@Suite struct FactJudgeStageConformanceTests {
    static func library() throws -> FactTemplateLibrary {
        let templates = FactJudgeStageVector.vector()["templates"] as! [String: Any]
        let definitions = try templates.keys.sorted().map { name in
            try JSONDecoder().decode(FactTemplateDefinition.self, from: JSONSerialization.data(withJSONObject: templates[name]!))
        }
        return try FactTemplateLibrary(definitions: definitions, digest: FactJudgeStageVector.digest())
    }

    /// Routes each span to its vector templates.
    struct Selector: FactSpanListSelector {
        let spans: [FactJudgeStageVector.Span]
        let templates: [String]
        func split(text: String, maximumContentTokens: Int) async throws -> [FactTemplateSourceSpan] {
            var start = 0
            return spans.map { span in
                let end = start + span.text.unicodeScalars.count
                defer { start = end }
                return FactTemplateSourceSpan(text: span.text, startScalar: start, endScalar: end)
            }
        }
        func find(text: String) async throws -> [FactTemplateFinding] {
            let chosen = spans.first { $0.text == text }!.templates
            return FactFinderList.ordered(templates.filter(chosen.contains).map { FactTemplateFinding(template: $0, confidence: 1) })
        }
    }
    /// Counts Tiny generations.
    actor Calls { var count = 0; func bump() { count += 1 } }

    static func extractor(judge: (any FactJudge)?, spans chosen: [FactJudgeStageVector.Span]? = nil, calls: Calls = Calls()) throws -> SelectedTinyFactExtractor {
        let spans = chosen ?? FactJudgeStageVector.spans()
        let library = try library()
        return SelectedTinyFactExtractor(
            spec: .init(providerID: "test", modelID: "tiny", modelVersion: "1", schemaVersion: "1",
                        extractorKind: .specializedModel, maximumInputCharacters: 10_000, maximumFactsPerSource: 16),
            library: library, selector: Selector(spans: spans, templates: library.templates.keys.sorted()), judge: judge
        ) { prompt, _ in
            // One call per list entry: the span is the prompt's text section, and the answer is that
            // span's output for the template whose key the prompt asks for.
            await calls.bump()
            let span = spans.first { prompt.hasPrefix("<|input|>\n### Text:\n" + $0.text + "\n\n### Template:\n") }!
            let outputs = try JSONSerialization.jsonObject(with: Data(span.raw.utf8)) as! [String: Any]
            let key = outputs.keys.first { prompt.contains("\n    \"" + $0 + "\": [\n") }!
            return String(decoding: try JSONSerialization.data(withJSONObject: [key: outputs[key]!]), as: UTF8.self)
        }
    }

    static func request() -> ShapedFactRequest {
        let text = FactJudgeStageVector.vector()["source"] as! String
        return .init(request: .init(sourceID: "source", sourceDigest: "digest", sourceText: text,
                                    eligibleSourceSpans: [.init(start: 0, end: text.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: text.utf8.count)],
                                    maximumFacts: 8),
                     sourceRevision: .init(estateID: "estate", sourceID: "source", contentDigest: "digest", contextRevision: ""),
                     shapeIDs: [], workBudget: .init(maximumInputTokens: 6144, maximumChunks: 8, maximumFacts: 8))
    }

    @Test("Every extraction case stores the vector's facts, confidences and rejected reasons, judge on and off, at each floor")
    func extractionCases() async throws {
        for item in FactJudgeStageVector.vector()["extraction_cases"] as! [[String: Any]] {
            let name = item["name"] as! String
            var judge: (any FactJudge)? = nil
            if item["judge"] as! Bool {
                var packageCase: [String: Any] = [:]
                if let table = item["table"] { packageCase["table"] = table }
                let root = try FactJudgeStageVector.package(packageCase)
                defer { try? FileManager.default.removeItem(at: root) }
                judge = try FactJudgePackage(directory: root, templateSHA256: FactJudgeStageVector.digest()).judge
            }
            let extractor = try Self.extractor(judge: judge)
            if let error = item["error"] as? String {
                #expect(error == "inference_failed", "\(name)")
                await #expect(performing: { _ = try await extractor.extractShaped(Self.request()) }, throws: { error in
                    if case FactExtractionError.inferenceFailed = error { return true }; return false
                })
                continue
            }
            var result = try await extractor.extractShaped(Self.request())
            if let floor = item["floor"] as? Double { result = FactConfidenceFloor.apply(try FactConfidenceFloor.validated(floor), to: result) }
            let expected = item["facts"] as! [[String: Any]]
            let payloads = result.canonicalCandidates.map { $0.canonicalValue.templatePayload! }
            #expect(payloads.map(\.template) == expected.map { $0["template"] as! String }, "\(name)")
            #expect(payloads.map(\.fields) == expected.map { $0["fields"] as! [String: String] }, "\(name)")
            #expect(payloads.map(\.confidence) == expected.map { $0["confidence"] as? Double }, "\(name)")
            #expect(payloads.map(\.finderConfidence) == expected.map { $0["finder_confidence"] as? Double }, "\(name)")
            #expect(result.canonicalCandidates.map(\.candidate.confidence) == expected.map { $0["confidence"] as! Double }, "\(name)")
            #expect(result.response.candidates == result.canonicalCandidates.map(\.candidate), "\(name)")
            #expect(result.rejectedReasons == item["rejected_reasons"] as! [String], "\(name)")
            let outcome: ShapedFactOutcome = switch item["outcome"] as! String {
                case "complete_with_results": .completeWithResults
                case "rejected": .rejected
                default: .completeEmpty
            }
            #expect(result.outcome == outcome, "\(name)")
        }
    }

    @Test("The floor accepts exactly the finite values in [0, 1]")
    func floorValues() throws {
        for item in FactJudgeStageVector.vector()["floor_values"] as! [[String: Any]] {
            let value = item["value"] as! Double
            if item["valid"] as! Bool { #expect(try FactConfidenceFloor.validated(value) == value) }
            else { #expect(throws: FactExtractionError.self) { try FactConfidenceFloor.validated(value) } }
        }
        for bad in [Double.nan, .infinity, -.infinity] {
            #expect(throws: FactExtractionError.self) { try FactConfidenceFloor.validated(bad) }
        }
        #expect(FactConfidenceFloor.defaultValue == 0)
    }

    @Test("The floor drops untyped candidates below it with one below_floor reason each")
    func responseFloorCases() throws {
        for item in FactJudgeStageVector.vector()["response_floor_cases"] as! [[String: Any]] {
            let response = FactExtractionResponse(sourceDigest: "d", providerID: "p", modelID: "m", modelVersion: "1", schemaVersion: "1",
                candidates: (item["confidences"] as! [Double]).map { FactCandidate(subject: "s", predicate: "p", object: "o", evidenceQuote: "q", confidence: $0) })
            let (kept, rejected) = FactConfidenceFloor.apply(item["floor"] as! Double, to: response)
            #expect(kept.candidates.map(\.confidence) == item["kept"] as! [Double], "\(item["name"]!)")
            #expect(rejected == Array(repeating: "below_floor", count: item["below_floor"] as! Int), "\(item["name"]!)")
        }
    }

    @Test("Every package case is accepted or refused as the vector states")
    func packageCases() throws {
        for item in FactJudgeStageVector.vector()["package_cases"] as! [[String: Any]] {
            let root = try FactJudgeStageVector.package(item)
            defer { try? FileManager.default.removeItem(at: root) }
            let loaded = Result { try FactJudgePackage(directory: root, templateSHA256: FactJudgeStageVector.digest()) }
            if item["valid"] as! Bool {
                let package = try loaded.get()
                #expect(package.identity == FactJudgeStageVector.sha(try Data(contentsOf: root.appendingPathComponent(FactJudgePackage.manifestName))))
                #expect(package.promptFormat == "judge-prompt-v1" && package.templateSHA256 == FactJudgeStageVector.digest())
            } else {
                #expect(throws: FactExtractionError.self, "\(item["name"]!)") { try loaded.get() }
            }
        }
    }

    @Test("A symbolic link in the package refuses it")
    func symbolicLinkIsRefused() throws {
        let root = try FactJudgeStageVector.package([:])
        defer { try? FileManager.default.removeItem(at: root) }
        try FileManager.default.createSymbolicLink(at: root.appendingPathComponent("link.json"),
                                                   withDestinationURL: root.appendingPathComponent(StubFactJudge.tableName))
        #expect(throws: FactExtractionError.invalidRequest("judge package holds a non-regular entry")) {
            try FactJudgePackage(directory: root, templateSHA256: FactJudgeStageVector.digest())
        }
    }

    /// Scores a candidate 0.1 in the span named `lowIn` and 0.9 elsewhere, and
    /// records every candidate it saw.
    actor SpanJudge: LocalScoringJudge {
        let lowIn: String
        var seen: [String] = []
        init(lowIn: String) { self.lowIn = lowIn }
        func score(_ candidate: FactJudgeCandidate, spanText: String) async throws -> Double {
            seen.append(candidate.template + ":" + spanText)
            #expect(candidate.variant == nil)
            return spanText == lowIn ? 0.1 : 0.9
        }
    }

    @Test("Only a candidate that will be stored is judged: a repeat from a later span keeps its first span's confidence")
    func repeatIsNotJudged() async throws {
        let judge = SpanJudge(lowIn: "Maya is 34. ")
        let result = try await Self.extractor(judge: judge).extractShaped(Self.request())
        let maya = result.canonicalCandidates.filter { $0.canonicalValue.templatePayload!.fields == ["subject": "Maya", "value": "34", "qualifier": ""] }
        #expect(maya.count == 1)
        #expect(maya.first?.canonicalValue.templatePayload?.sourceRowID == "source#0")
        #expect(maya.first?.candidate.confidence == 0.1)
        #expect(result.rejectedReasons == ["age:ungrounded"])
        #expect(await judge.seen == ["age:Maya is 34. ", "occupation:Maya works at Acme as a nurse. ", "age:Leo is 29. "])
    }

    struct ThrowingJudge: LocalScoringJudge {
        let error: FactExtractionError
        func score(_ candidate: FactJudgeCandidate, spanText: String) async throws -> Double { throw error }
    }

    /// The Rust twin is `a_judge_error_on_the_first_of_two_entries_fails_the_source_before_the_second_generates`.
    @Test("A judge error on the first of a span's two entries fails the source before the second generates")
    func judgeErrorOnTheFirstOfTwoEntriesFailsTheSource() async throws {
        let text = "Maya is 34. Maya works at Acme as a nurse."
        let twoEntries = [FactJudgeStageVector.Span(text: text, templates: ["age", "occupation"],
                           raw: #"{"age":[{"subject":"Maya","value":"34","qualifier":""}],"occupation":[{"subject":"Maya","value":"nurse","qualifier":"Acme"}]}"#)]
        let calls = Calls()
        let extractor = try Self.extractor(judge: ThrowingJudge(error: .needsSubdivision("judge")), spans: twoEntries, calls: calls)
        let request = ShapedFactRequest(request: .init(sourceID: "source", sourceDigest: "digest", sourceText: text,
                eligibleSourceSpans: [.init(start: 0, end: text.unicodeScalars.count, startUTF8Byte: 0, endUTF8Byte: text.utf8.count)],
                maximumFacts: 8),
            sourceRevision: .init(estateID: "estate", sourceID: "source", contentDigest: "digest", contextRevision: ""),
            shapeIDs: [], workBudget: .init(maximumInputTokens: 6144, maximumChunks: 8, maximumFacts: 8))
        await #expect(performing: { _ = try await extractor.extractShaped(request) }, throws: { thrown in
            if case FactExtractionError.inferenceFailed(let reason) = thrown { return reason.hasPrefix("judge: ") }; return false
        })
        #expect(await calls.count == 1)
    }

    /// `unavailable` (the judge's runtime could not run it now) propagates, so
    /// the source waits. Rust twin: `every_judge_error_but_unavailable_fails_the_source_as_inference_failed`.
    @Test("Any judge error but unavailable fails the source as inferenceFailed and never triggers a subdivision")
    func judgeErrorFailsTheSource() async throws {
        for error in [FactExtractionError.needsSubdivision("judge"), .inferenceFailed("judge")] {
            let extractor = try Self.extractor(judge: ThrowingJudge(error: error))
            await #expect(performing: { _ = try await extractor.extractShaped(Self.request()) }, throws: { thrown in
                if case FactExtractionError.inferenceFailed(let reason) = thrown { return reason.hasPrefix("judge: ") }; return false
            })
        }
        let waiting = try Self.extractor(judge: ThrowingJudge(error: .unavailable("judge")))
        await #expect(throws: FactExtractionError.unavailable("judge: judge")) { _ = try await waiting.extractShaped(Self.request()) }
    }
}
