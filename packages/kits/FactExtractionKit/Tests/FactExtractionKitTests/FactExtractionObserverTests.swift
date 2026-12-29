import Foundation
import Synchronization
import Testing
import FactExtractionKit
@testable import FactExtractionKitProviders

/// The selected-Tiny extractor's observer: each extraction
/// reports its record, then each entry's generation and parse, then each
/// scored candidate, once, in send order; each model call is reported as it
/// returns; an answer kept by a prefetch is reported with its call's seconds
/// and the prefetch's own walks report nothing but their model calls. Rust
/// twin: the `observer_*` tests in `rust-providers/src/selected_tiny_fact_extractor/tests/observer.rs`.
@Suite struct FactExtractionObserverTests {
    /// The parser vector's `residence:well_formed` case: one grounded fact.
    static let text = "Yesterday, Maya came up; Lisbon harbor came up; the blue bicycle came up. Russian tea was served."
    static let raw = #"{"residence": [{"Subject": "Maya", "Value": "Lisbon harbor", "Qualifier": "the blue bicycle"}]}"#

    final class Recorder: FactExtractionObserver, Sendable {
        private let events = Mutex<[FactExtractionObservation]>([])
        func observe(_ observation: FactExtractionObservation) { events.withLock { $0.append(observation) } }
        var all: [FactExtractionObservation] { events.withLock { $0 } }
    }

    /// One span, routed to `residence` and then `origin`.
    struct TwoEntries: FactSpanListSelector {
        func split(text: String, maximumContentTokens: Int) async throws -> [FactTemplateSourceSpan] {
            [.init(text: text, startScalar: 0, endScalar: text.unicodeScalars.count)]
        }
        func find(text: String) async throws -> [FactTemplateFinding] {
            [.init(template: "residence", confidence: 0.9), .init(template: "origin", confidence: 0.4)]
        }
    }

    struct FixedJudge: LocalScoringJudge {
        func score(_ candidate: FactJudgeCandidate, spanText: String) async throws -> Double { 0.75 }
        func releaseModel() async {}
    }

    private func extractor(_ recorder: Recorder) throws -> SelectedTinyFactExtractor {
        let library = try FactTemplateLibrary(directory: TemplateProjectionConformanceTests.conformance
            .appendingPathComponent("template_projection_v2_templates"), digest: "observer")
        return SelectedTinyFactExtractor(
            spec: FactExtractorModelSpec(providerID: "test", modelID: "tiny", modelVersion: "1", schemaVersion: "1",
                                         extractorKind: .specializedModel, maximumInputCharacters: 100_000, maximumFactsPerSource: 64),
            library: library, selector: TwoEntries(), judge: FixedJudge(), observer: recorder) { prompt, _ in
                prompt.contains(#""residence""#) ? Self.raw : #"{"origin": []}"#
            }
    }

    private var request: ShapedFactRequest {
        ShapedFactRequest(
            request: FactExtractionRequest(sourceID: "s", sourceDigest: "d", sourceText: Self.text,
                eligibleSourceSpans: [FactSourceSpan(start: 0, end: Self.text.unicodeScalars.count, startUTF8Byte: 0,
                                                     endUTF8Byte: Self.text.utf8.count)], maximumFacts: 64),
            sourceRevision: .init(estateID: "e", sourceID: "s", contentDigest: "d", contextRevision: ""),
            shapeIDs: [], workBudget: .init(maximumInputTokens: 6144, maximumChunks: 8, maximumFacts: 64))
    }

    private func calls(_ events: [FactExtractionObservation]) -> [(FactExtractionStage, Double)] {
        events.compactMap { if case .modelCall(let stage, let seconds) = $0 { return (stage, seconds) } else { return nil } }
    }

    @Test("an extraction reports its record, generations, parses and judge scores once, in send order")
    func extractionReportsEachStageOnce() async throws {
        let recorder = Recorder()
        let result = try await extractor(recorder).extractShaped(request)
        #expect(result.canonicalCandidates.count == 1)
        let events = recorder.all
        #expect(calls(events).map(\.0) == [.find, .generate, .judge, .generate])
        let reports = events.filter { if case .modelCall = $0 { false } else { true } }
        guard reports.count == 4,
              case .record(let source, let spans, let route, let finderSeconds) = reports[0],
              case .generation(_, let span, let selection, let prompt, let raw, let seconds, let accepted, let refusals) = reports[1],
              case .judged(_, _, let judgedSelection, let fields, let confidence, let judgeSeconds) = reports[2],
              case .generation(_, _, let second, _, let secondRaw, _, let secondAccepted, _) = reports[3]
        else { Issue.record("unexpected reports \(reports)"); return }
        #expect(source == "s" && spans.count == 1 && route.entries.count == 2 && route.groups.isEmpty)
        #expect(finderSeconds == calls(events)[0].1)
        #expect(span == 0 && selection.key == "residence" && prompt.hasPrefix("<|input|>") && raw == Self.raw)
        #expect(seconds == calls(events)[1].1)
        #expect(accepted == [FactParsedRow(fields: ["qualifier": "the blue bicycle", "subject": "Maya", "value": "Lisbon harbor"],
                                           evidence: "Maya came up; Lisbon harbor came up; the blue bicycle")])
        #expect(refusals.isEmpty)
        #expect(judgedSelection.key == "residence" && fields["value"] == "Lisbon harbor" && confidence == 0.75)
        #expect(judgeSeconds == calls(events)[2].1)
        #expect(second.key == "origin" && secondRaw == #"{"origin": []}"# && secondAccepted.isEmpty)
    }

    @Test("a prefetch reports only its model calls; the extraction reports what it kept, with the calls' seconds")
    func prefetchReportsModelCallsAndTheExtractionReportsOnce() async throws {
        let recorder = Recorder()
        let extractor = try extractor(recorder)
        await extractor.prefetch([request])
        let prefetched = recorder.all
        #expect(prefetched.allSatisfy { if case .modelCall = $0 { true } else { false } })
        #expect(calls(prefetched).map(\.0) == [.find, .generate, .generate, .judge])
        _ = try await extractor.extractShaped(request)
        await extractor.endPrefetch()
        let after = Array(recorder.all.dropFirst(prefetched.count))
        #expect(calls(after).isEmpty, "the extraction read every answer the prefetch kept")
        #expect(after.count == 4)
        if case .generation(_, _, _, _, _, let seconds, _, _) = after[1] { #expect(seconds == calls(prefetched)[1].1) }
        if case .judged(_, _, _, _, _, let seconds) = after[2] { #expect(seconds == calls(prefetched)[3].1) }
    }

    @Test("an entry whose generation asks for a subdivision is reported with no raw output as incomplete_output")
    func subdivisionIsReportedAsIncompleteOutput() async throws {
        let recorder = Recorder()
        let library = try FactTemplateLibrary(directory: TemplateProjectionConformanceTests.conformance
            .appendingPathComponent("template_projection_v2_templates"), digest: "observer")
        let extractor = SelectedTinyFactExtractor(
            spec: FactExtractorModelSpec(providerID: "test", modelID: "tiny", modelVersion: "1", schemaVersion: "1",
                                         extractorKind: .specializedModel, maximumInputCharacters: 100_000, maximumFactsPerSource: 64),
            library: library, selector: TwoEntries(), observer: recorder) { prompt, _ in
                guard prompt.contains(#""residence""#) else { throw FactExtractionError.needsSubdivision("output ended without a complete JSON object") }
                return Self.raw
            }
        let result = try await extractor.extractShaped(request)
        #expect(result.rejectedReasons == ["origin:incomplete_output"])
        let generations = recorder.all.compactMap { event -> (String, String?, [FactParsedRow], [String])? in
            if case .generation(_, _, let selection, _, let raw, _, let accepted, let refusals) = event { return (selection.key, raw, accepted, refusals) }
            return nil
        }
        #expect(generations.count == 2)
        #expect(generations.last?.0 == "origin" && generations.last?.1 == nil && generations.last?.2.isEmpty == true)
        #expect(generations.last?.3 == ["origin:incomplete_output"])
    }
}
