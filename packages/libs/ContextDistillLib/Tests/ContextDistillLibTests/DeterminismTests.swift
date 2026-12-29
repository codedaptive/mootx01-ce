// Determinism gates (RULINGS R-121 item 2).
//
// The complete reducer and the learned compressor must take every input from the
// caller: reference-expansion limits for the reducer and the distiller, and `now` for
// the compressor. These tests supply them explicitly and never read the user's
// settings directory or the wall clock. The settings initializer test loads only
// UUID-named temporary directories, which it cleans up.

import Foundation
import MootProductIdentity
import Testing
@testable import ContextDistillLib

@Test func limitsFromSettingsCarryTheSettingsFields() throws {
    let fileManager = FileManager.default
    let emptyDirectory = fileManager.temporaryDirectory.appendingPathComponent(
        "context-distill-default-settings-\(UUID().uuidString)", isDirectory: true)
    try fileManager.createDirectory(at: emptyDirectory, withIntermediateDirectories: false)
    defer { try? fileManager.removeItem(at: emptyDirectory) }

    let defaults = MootProductIdentity.Settings.load(configurationDirectory: emptyDirectory)
    #expect(ReferenceExpansionLimits(settings: defaults)
        == ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64))

    let modifiedDirectory = fileManager.temporaryDirectory.appendingPathComponent(
        "context-distill-modified-settings-\(UUID().uuidString)", isDirectory: true)
    try fileManager.createDirectory(at: modifiedDirectory, withIntermediateDirectories: false)
    defer { try? fileManager.removeItem(at: modifiedDirectory) }

    let configuration = Data(
        #"{"context_distill":{"reference_expansion_max_bytes":4096,"reference_expansion_max_ratio":7}}"#.utf8)
    try configuration.write(to: modifiedDirectory.appendingPathComponent("config.json"))
    let modified = MootProductIdentity.Settings.load(configurationDirectory: modifiedDirectory)
    let limits = ReferenceExpansionLimits(settings: modified)
    #expect(limits == ReferenceExpansionLimits(maxBytes: 4_096, maxRatio: 7))
    #expect(limits.maxBytes == 4_096)
    #expect(limits.maxRatio == 7)
}

@Test func reducerWithSuppliedLimitsIsDeterministic() throws {
    let source = repeatedLineSource()
    let limits = ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)
    let first = try CompleteContentReducer.distill(source, limits: limits)
    let second = try CompleteContentReducer.distill(source, limits: limits)

    // The source must actually compact, or the equalities below prove nothing.
    #expect(first.text != source)
    #expect(first.outputTokens < first.originalTokens)
    #expect(first.referenceExpansionError == nil)

    #expect(first.text.utf8.elementsEqual(second.text.utf8))
    #expect(first.representationSHA256 == second.representationSHA256)
    #expect(first.originalTokens == second.originalTokens)
    #expect(first.outputTokens == second.outputTokens)
    #expect(first.referenceExpansionError == second.referenceExpansionError)
}

@Test func reducerTightLimitYieldsReferenceExpansionError() throws {
    let source = repeatedLineSource()

    // The same source: generous limits expand it, tight limits trip the byte bound.
    let generous = try CompleteContentReducer.distill(
        source, limits: ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64))
    #expect(generous.referenceExpansionError == nil)
    #expect(generous.text != source)

    let tight = try CompleteContentReducer.distill(
        source, limits: ReferenceExpansionLimits(maxBytes: 1_000, maxRatio: 5))
    let error = try #require(tight.referenceExpansionError)
    #expect(error.code == "reference_expansion_limit_exceeded")
    #expect(error.message == "Reference expansion limit exceeded")
    #expect(error.maxBytes == 1_000)
    #expect(error.maxRatio == 5)
    #expect(error.attemptedBytes > 1_000)
    // An error keeps the exact input and never reports visible references.
    #expect(tight.text.utf8.elementsEqual(source.utf8))
    #expect(!tight.visibleRefs)

    // The shared vector takes the visible-reference path. Its first DEFINE line is
    // 32,788 bytes including its marker and newline, so a 4,096-byte supplied limit trips there. The reported
    // limits must be the supplied ones, not the vector's shipped values.
    struct Vector: Decodable {
        let definition_bytes: Int
        let repeat_count: Int
        let error_code: String
        let error_message: String
    }
    let url = try #require(Bundle.module.url(forResource: "reference-expansion-limits",
        withExtension: "json", subdirectory: "Vectors"))
    let vector = try JSONDecoder().decode(Vector.self, from: Data(contentsOf: url))
    let definition = String(repeating: "x", count: vector.definition_bytes) + "\n"
    let head = CompleteText.notice + CompleteText.refLegend
    let body = "[[TSREF:1 DEFINE]] " + definition
        + String(repeating: "[[TSREF:1 REPEAT]]\n", count: vector.repeat_count)
    let vectorSource = head + body
    let shared = try CompleteContentReducer.distill(
        vectorSource, limits: ReferenceExpansionLimits(maxBytes: 4_096, maxRatio: 7))
    let sharedError = try #require(shared.referenceExpansionError)
    #expect(sharedError.code == vector.error_code)
    #expect(sharedError.message == vector.error_message)
    #expect(sharedError.maxBytes == 4_096)
    #expect(sharedError.maxRatio == 7)
    #expect(shared.text.utf8.elementsEqual(vectorSource.utf8))

    // Use the Rust twin's compact visible-reference input for the ratio-only check.
    // Its 200-byte definition and twenty repeats expand to 4,221 bytes, exceeding
    // the 872-byte input while remaining well within the generous byte limit.
    let ratioSource = head + "[[TSREF:1 DEFINE]] " + String(repeating: "x", count: 200) + "\n"
        + String(repeating: "[[TSREF:1 REPEAT]]\n", count: 20)
    let ratioOnly = try CompleteContentReducer.distill(
        ratioSource, limits: ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 1))
    let ratioError = try #require(ratioOnly.referenceExpansionError)
    #expect(ratioError.maxBytes == 8_388_608)
    #expect(ratioError.maxRatio == 1)
    #expect(ratioError.attemptedBytes > ratioSource.utf8.count)
    #expect(ratioError.attemptedBytes <= ratioError.maxBytes)
    #expect(ratioOnly.text.utf8.elementsEqual(ratioSource.utf8))
    #expect(!ratioOnly.visibleRefs)
}

@Test func completeDispatchUsesTheDistillersLimits() throws {
    let source = repeatedLineSource()
    let input = DistillationInput(original: source)
    let tightLimits = ReferenceExpansionLimits(maxBytes: 1_000, maxRatio: 5)
    let generousLimits = ReferenceExpansionLimits(maxBytes: 8_388_608, maxRatio: 64)

    let tight = ContextDistiller(referenceExpansionLimits: tightLimits)
        .distill(input, converter: .completeFormV6)
    let generous = ContextDistiller(referenceExpansionLimits: generousLimits)
        .distill(input, converter: .completeFormV6)

    // Tight limits keep the original core; generous limits let the reducer compact it.
    #expect(tight.compactCore.utf8.elementsEqual(source.utf8))
    #expect(generous.compactCore != source)
    #expect(generous.compactCore.utf8.count < source.utf8.count)

    // The dispatched core equals the reducer's output under the same limits.
    let tightReduced = try CompleteContentReducer.distill(source, limits: tightLimits)
    let generousReduced = try CompleteContentReducer.distill(source, limits: generousLimits)
    #expect(tight.compactCore.utf8.elementsEqual(tightReduced.text.utf8))
    #expect(generous.compactCore.utf8.elementsEqual(generousReduced.text.utf8))
}

@Test func compressorDeadlineIsSuppliedNowPlusAllowance() async {
    #expect(LearnedEvidenceCompressor.scorerDeadlineAllowance == 30)

    let blocks = [
        AttributedEvidenceBlock(sourceID: "source-a", sourceRevision: "1",
            text: "Alpha beta gamma delta epsilon zeta eta theta", attribution: "source"),
        AttributedEvidenceBlock(sourceID: "source-b", sourceRevision: "1",
            text: "Iota kappa lambda mu nu xi omicron pi rho sigma", attribution: "source"),
    ]
    let request = CompressionRequest(blocks: blocks, strategy: .learnedPreferred, targetTokens: 3,
        tokenizerBudgetID: "whitespace-test-v1", workLimit: 100)
    let now = Date(timeIntervalSince1970: 1_700_000_000)

    let log = DeadlineLog()
    let first = await LearnedEvidenceCompressor.compress(request,
        scorer: DeadlineRecordingScorer(log: log), now: now, deterministic: { $0 })
    let calls = await log.calls

    // Both scoring paths ran, and every deadline is the supplied now plus the allowance.
    #expect(calls.contains { $0.method == "scoreLLMLingua" })
    #expect(calls.contains { $0.method == "score" })
    #expect(calls.allSatisfy { $0.deadline == now.addingTimeInterval(30) })
    // The learned path completed, so the result is not a deterministic fallback.
    #expect(first.strategyApplied == .learnedPreferred)

    // The same now gives the same blocks and status.
    let again = await LearnedEvidenceCompressor.compress(request,
        scorer: DeadlineRecordingScorer(log: DeadlineLog()), now: now, deterministic: { $0 })
    #expect(again.blocks == first.blocks)
    #expect(again.status == first.status)
    #expect(again.actualTokens == first.actualTokens)

    // A different now moves every deadline with it: the value comes from the caller.
    let later = Date(timeIntervalSince1970: 1_800_000_000)
    let laterLog = DeadlineLog()
    _ = await LearnedEvidenceCompressor.compress(request,
        scorer: DeadlineRecordingScorer(log: laterLog), now: later, deterministic: { $0 })
    let laterCalls = await laterLog.calls
    #expect(!laterCalls.isEmpty)
    #expect(laterCalls.allSatisfy { $0.deadline == later.addingTimeInterval(30) })
}
