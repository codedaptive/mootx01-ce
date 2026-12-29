import Foundation
import Synchronization
import Testing
@testable import ModelRuntimeKit

/// A clock that moves 10 ms on every reading.
private final class SteppingClock: Sendable {
    private let base = ContinuousClock.now
    private let readings = Mutex(0)
    func now() -> ContinuousClock.Instant {
        readings.withLock { count in
            count += 1
            return base.advanced(by: .milliseconds(10 * count))
        }
    }
}

private struct Echo: HostedSpanEncoder {
    func encode(_ texts: [String], as kind: HostedTextKind) async throws -> [[Float]] {
        if texts == ["bad"] { throw ModelHostError.notHosted("bad input") }
        return texts.map { [Float($0.count)] }
    }
    func hostedPlacement() async -> HostedPlacement? { HostedPlacement(unit: .neuralEngine) }
}

private struct Scorer: HostedPairScorer {
    let unit: ModelComputeUnit
    func score(query: String, passages: [String]) async throws -> [Float] { passages.map { _ in 1 } }
    func hostedPlacement() async -> HostedPlacement? { HostedPlacement(unit: unit) }
}

/// A classifier backend that returns no scores and covers no labels.
private struct Labeller: ModelRuntimeBackend {
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        RuntimeClassification(requestID: request.requestID, scores: [], coveredLabels: 0, truncated: false)
    }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration { throw RuntimeFailure.unsupportedPackage }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample { RuntimeMemorySample(residentBytes: nil, workerBytes: nil, sampledAt: now) }
    func unload() async {}
}

/// The bench workload (MODELRUNTIMEKIT_SPEC § The model worker program,
/// bench).
@Suite("Model bench")
struct ModelBenchTests {
    @Test("nearest-rank percentiles")
    func percentiles() {
        #expect(ModelBench.percentile([], 0.5) == nil)
        #expect(ModelBench.percentile([4, 1, 3, 2], 0.5) == 2)
        #expect(ModelBench.percentile(Array(1...20).map(Double.init), 0.95) == 19)
        #expect(ModelBench.percentile([7], 0.95) == 7)
    }

    @Test("a run times the load, then every item, and counts the failures")
    func anEncoderRun() async throws {
        let spanEncoders: [String: ModelHostLoaders.SpanEncoderLoader] = ["m": { _, _ in Echo() }]
        let host = ModelHost(loaders: ModelHostLoaders(spanEncoders: spanEncoders))
        let clock = SteppingClock()
        var loaded: Int = 0
        let report: ModelBenchReport = await ModelBench.encoder(host: host, model: "m", texts: ["a", "bad", "ccc"], repeats: 2,
                                              now: { clock.now() }, afterLoad: { loaded += 1 })
        #expect(loaded == 1)
        #expect(report.kind == "encoder" && report.inputs == 3 && report.repeats == 2 && report.items == 6)
        #expect(report.loadSeconds == 0.01 && report.msPerItemMedian == 10 && report.msPerItemP95 == 10)
        #expect(report.failures == 2 && report.firstFailure == "bad input: not hosted by this process")
        let expectedReportLoadState: [ModelLoadStatus] = [ModelLoadStatus(model: "m", state: .running, unit: .neuralEngine)]
        #expect(report.loadState == expectedReportLoadState)
        let reportData: Data = try JSONEncoder().encode(report)
        let json: [String: Any] = try #require(JSONSerialization.jsonObject(with: reportData) as? [String: Any])
        let jsonP95: Double? = json["msPerItemP95"] as? Double
        #expect(jsonP95 == 10)
        let jsonLoadSeconds: Double? = json["loadSeconds"] as? Double
        #expect(jsonLoadSeconds == 0.01)
        let actualLoadState: NSArray? = json["loadState"] as? NSArray
        let expectedLoadState: NSArray? = try JSONSerialization.jsonObject(with: Data(#"[{"model":"m","state":"running","unit":"neural-engine"}]"#.utf8)) as? NSArray
        #expect(actualLoadState == expectedLoadState)
        let absent: ModelBenchReport = await ModelBench.encoder(host: host, model: "absent", texts: ["a"], repeats: 3, now: { clock.now() },
                                              afterLoad: { loaded += 1 })
        #expect(loaded == 1, "no load, no sample")
        let longer: ModelBenchReport = await ModelBench.encoder(host: host, model: "m", texts: ["a"], repeats: 1, now: { clock.now() },
                                              minimumSeconds: 0.1)
        #expect(longer.items > 1 && longer.failures == 0)
        let none: ModelBenchReport = await ModelBench.encoder(host: host, model: "m", texts: [], repeats: 3, now: { clock.now() })
        #expect(none.firstFailure == "no inputs" && none.items == 0)
        let pairScorers: [String: ModelHostLoaders.PairScorerLoader] = ["s": { _, unit in Scorer(unit: unit) }]
        let scored = ModelHost(loaders: ModelHostLoaders(pairScorers: pairScorers))
        let pairs: ModelBenchReport = await ModelBench.pair(host: scored, model: "s", pairs: [(query: "q", passage: "p")], repeats: 3,
                                          now: { clock.now() })
        #expect(pairs.kind == "pair" && pairs.items == 3 && pairs.failures == 0 && pairs.loadState.first?.unit == .neuralEngine)
        let backends: ModelHostLoaders.BackendLoader = { _, _ in (Labeller(), HostedPlacement(unit: .gpu)) }
        let backed = ModelHost(loaders: ModelHostLoaders(backends: backends))
        let descriptor = try validDescriptor()
        let request = ClassificationRequest(requestID: UUID(), text: "t", labels: [RuntimeLabel(id: "a", text: "a")],
                                            multiLabel: false, taskRecipe: "r", limit: 1, deadline: Date(timeIntervalSince1970: 0))
        let classified: ModelBenchReport = await ModelBench.classifier(host: backed, descriptor: descriptor, judgeTemplateSHA256: nil,
                                                     requests: [request], repeats: 2, now: { clock.now() })
        #expect(classified.kind == "classifier" && classified.model == descriptor.packageID && classified.items == 2 && classified.failures == 0)
        let expectedClassifiedLoadState: [ModelLoadStatus] = [ModelLoadStatus(model: descriptor.packageID, state: .running, unit: .gpu)]
        #expect(classified.loadState == expectedClassifiedLoadState)
        #expect(absent.loadSeconds == nil && absent.items == 0 && absent.failures == 1 && absent.msPerItemMedian == nil)
    }

    @Test("the classifier passes its judge template digest to the load")
    func classifierPassesTheJudgeTemplateDigest() async throws {
        let digests = Mutex<[String?]>([])
        let host = ModelHost(loaders: ModelHostLoaders(backends: { _, digest in
            digests.withLock { $0.append(digest) }
            return (Labeller(), HostedPlacement(unit: .gpu))
        }))
        let clock = SteppingClock()
        let descriptor = try validDescriptor()
        let request = ClassificationRequest(requestID: UUID(), text: "t", labels: [RuntimeLabel(id: "a", text: "a")],
                                            multiLabel: false, taskRecipe: "r", limit: 1, deadline: Date(timeIntervalSince1970: 0))
        let report = await ModelBench.classifier(host: host, descriptor: descriptor,
                                                 judgeTemplateSHA256: "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08",
                                                 requests: [request], repeats: 2, now: { clock.now() })
        #expect(digests.withLock { $0 } == ["9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08"])
        #expect(report.failures == 0)
    }
}
