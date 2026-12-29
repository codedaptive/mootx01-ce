// EncoderComputeUnitsTests.swift
// The estate's encoder compute-unit settings and the bulk lane's encoder;
// design notes in EncoderActivationTests.swift.

import Testing
import Foundation
import LocusKit
import CorpusKit
import CorpusKitProviders
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

/// An encoder placed on the unit it was asked for, or on a stated fallback.
private final class UnitPlacedEncoder: SpanEncoder, @unchecked Sendable {
    let spec = EncoderModelSpec(row: GeniusLocusKit.defaultEncoderModelRow(isActive: true))
    let placement: ComputePlacement
    init(_ placement: ComputePlacement) { self.placement = placement }
    private func vector() -> [Float] {
        var v = [Float](repeating: 0, count: spec.dim)
        v[0] = 1
        return v
    }
    func encodeQuery(_ text: String) async throws -> [Float] { vector() }
    func encodeSpans(_ spans: [String]) async throws -> [[Float]] { spans.map { _ in vector() } }
    func computePlacement() async -> ComputePlacement? { placement }
}

/// Counts the bulk builds and records the unit each asked for.
private final class BulkBuilds: @unchecked Sendable {
    private let lock = NSLock()
    private var units: [ComputePlacement.Unit] = []
    var requested: [ComputePlacement.Unit] { lock.withLock { units } }
    func build(_ spec: EncoderModelSpec, _ unit: ComputePlacement.Unit) -> any SpanEncoder {
        lock.withLock { units.append(unit) }
        return UnitPlacedEncoder(.on(unit))
    }
}

@Suite("Encoder compute units — the estate's encoder settings", .scratchDirectory)
struct EncoderComputeUnitsTests {

    private func parse(_ text: String) throws -> EncoderComputeUnits {
        try EncoderComputeUnits.parse(configData: Data(text.utf8))
    }

    @Test("absent file, section or key is neural-engine for both lanes; each unit reads; a bad value is refused with the key named")
    func parseTheSettings() throws {
        let missing = TestScratch.directory.appendingPathComponent("no-settings-\(UUID().uuidString)")
        #expect(try EncoderComputeUnits.read(settingsDirectory: missing) == .default)
        #expect(try parse(#"{"fact_extraction":{}}"#) == .default)
        #expect(try parse(#"{"encoder":{}}"#) == .default)
        for unit in ComputePlacement.Unit.allCases {
            #expect(try parse(#"{"encoder":{"compute_unit":"\#(unit.rawValue)"}}"#)
                == EncoderComputeUnits(compute: unit, bulk: .neuralEngine))
            #expect(try parse(#"{"encoder":{"bulk_compute_unit":"\#(unit.rawValue)"}}"#)
                == EncoderComputeUnits(compute: .neuralEngine, bulk: unit))
        }
        for (text, reason) in [
            (#"{"encoder":{"compute_unit":"neural_engine"}}"#, "encoder.compute_unit must be neural-engine, gpu or cpu"),
            (#"{"encoder":{"bulk_compute_unit":"metal"}}"#, "encoder.bulk_compute_unit must be neural-engine, gpu or cpu"),
            (#"{"encoder":{"bulk_compute_unit":1}}"#, "encoder.bulk_compute_unit must be neural-engine, gpu or cpu"),
            (#"{"encoder":"gpu"}"#, "encoder configuration must be an object"),
            (#"[1]"#, "encoder configuration must be an object"),
            (#"{"encoder":{"compute_unit":"gpu",}}"#, "encoder configuration must be an object"),
            (#"{"encoder":{"compute_unit":"gpu","compute_unit":"cpu"}}"#, "encoder configuration repeats a key"),
        ] {
            #expect(throws: EncoderComputeUnits.Refusal(description: reason)) { try parse(text) }
        }
    }

    @Test("matching units share one encoder: the bulk lane gets the recall lane's and nothing else loads")
    func matchingUnitsShareOneEncoder() async throws {
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(SpyResolver())
        let url = scratchURL(prefix: "glk-encoder-act")
        let handle = try await kit.provision(newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url),
                                             owner: OwnerCredentials(ownerIdentifier: "units-shared"),
                                             params: glkParams(estateName: "UnitsSharedEstate"), now: fixedReferenceTime)
        let builds = BulkBuilds()
        await kit.installSpanEncoderMaker { spec, unit, _, _ in builds.build(spec, unit) }
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .gpu))
        let recall = UnitPlacedEncoder(.on(.gpu))
        await kit.registerSpanEncoder(recall, for: handle)
        await kit.setModelDirectoryResolver(FixedDirectoryResolver(directory: TestScratch.directory))
        let bulk = try #require(await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime))
        #expect((unwatchedSpanEncoder(bulk) as? UnitPlacedEncoder) === recall)
        #expect(builds.requested.isEmpty)
        try await kit.close(handle)
    }

    @Test("a different bulk unit gets a distinct encoder on that unit, once, held after the span-encode queue drains")
    func aDifferentBulkUnitGetsItsOwnEncoder() async throws {
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(SpyResolver())
        let url = scratchURL(prefix: "glk-encoder-act")
        let handle = try await kit.provision(newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url),
                                             owner: OwnerCredentials(ownerIdentifier: "units-bulk"),
                                             params: glkParams(estateName: "UnitsBulkEstate"), now: fixedReferenceTime)
        let builds = BulkBuilds()
        await kit.installSpanEncoderMaker { spec, unit, _, _ in builds.build(spec, unit) }
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .neuralEngine, bulk: .gpu))
        let recall = UnitPlacedEncoder(.neuralEngine)
        await kit.registerSpanEncoder(recall, for: handle)
        await kit.setModelDirectoryResolver(FixedDirectoryResolver(directory: TestScratch.directory))
        #expect((unwatchedSpanEncoder(await kit.spanEncoder(for: handle, lane: .recall, now: fixedReferenceTime)) as? UnitPlacedEncoder) === recall)
        let first = try #require(await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime))
        let again = try #require(await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime))
        let built = try #require(unwatchedSpanEncoder(first) as? UnitPlacedEncoder)
        #expect(built !== recall)
        #expect(built === (unwatchedSpanEncoder(again) as? UnitPlacedEncoder), "one bulk program, built once")
        #expect(builds.requested == [.gpu])
        #expect(await first.computePlacement() == .on(.gpu))

        let now = Date(timeIntervalSince1970: 1_790_000_000)
        var remaining = try await kit.dutyDebt(.spanEncode, in: handle, now: now)
        #expect(remaining > 0)
        for _ in 0..<10 where remaining > 0 {
            #expect(await kit.encoderPlacements(for: handle).first { $0.kind == .span && $0.lane == .bulk }?.unit == .gpu)
            _ = try await kit.enqueueDuty(.spanEncode, in: handle, now: now)
            remaining = try await kit.drainDuty(.spanEncode, in: handle, now: now).remainingDebt
        }
        #expect(remaining == 0)
        let reports = await kit.encoderPlacements(for: handle)
        #expect(reports.first { $0.kind == .span && $0.lane == .bulk }
            == EncoderPlacementReport(kind: .span, lane: .bulk, modelID: EncoderModelSeed.modelID,
                                      requestedUnit: .gpu, unit: .gpu))
        let retained = try #require(await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime))
        #expect(try #require(unwatchedSpanEncoder(retained) as? UnitPlacedEncoder) === built)
        #expect(builds.requested == [.gpu])
        try await kit.close(handle)
    }

    @Test("two concurrent bulk requests share one load, and the bulk encoder stays loaded after the fact-vector pass")
    func concurrentBulkRequestsShareOneLoad() async throws {
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(SpyResolver())
        let url = scratchURL(prefix: "glk-encoder-act")
        let handle = try await kit.provision(newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url),
                                             owner: OwnerCredentials(ownerIdentifier: "units-concurrent"),
                                             params: glkParams(estateName: "UnitsConcurrentEstate"), now: fixedReferenceTime)
        let builds = BulkBuilds()
        let (release, makerGate) = AsyncStream<Void>.makeStream()
        defer { makerGate.finish() }
        await kit.installSpanEncoderMaker { spec, unit, _, _ in
            for await _ in release {}
            return builds.build(spec, unit)
        }
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .neuralEngine, bulk: .cpu))
        await kit.registerSpanEncoder(UnitPlacedEncoder(.neuralEngine), for: handle)
        await kit.setModelDirectoryResolver(FixedDirectoryResolver(directory: TestScratch.directory))
        let (started, requestStarted) = AsyncStream<Void>.makeStream()
        /// Signals on the kit's executor, then enters the request without an intervening suspension.
        @Sendable func request(_ isolatedKit: isolated GeniusLocusKit) async -> (any SpanEncoder)? {
            requestStarted.yield(())
            return await isolatedKit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime)
        }
        async let first = request(kit)
        async let second = request(kit)
        var requests = started.makeAsyncIterator()
        _ = await requests.next()
        _ = await requests.next()
        makerGate.finish()
        let (a, b) = await (first, second)
        #expect(try #require(unwatchedSpanEncoder(a) as? UnitPlacedEncoder) === (unwatchedSpanEncoder(b) as? UnitPlacedEncoder))
        #expect(builds.requested == [.cpu], "one load for both requests")
        _ = try await kit.encodeOwedFactVectors(handle, now: Date(timeIntervalSince1970: 1_790_000_000))
        #expect(await kit.encoderPlacements(for: handle).first { $0.kind == .span && $0.lane == .bulk }?.unit == .cpu)
        try await kit.close(handle)
    }

    @Test("the span-encode drain names the bulk lane's unit, or that the bulk encoder is not loaded")
    func drainStatusNamesTheBulkUnit() async throws {
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(SpyResolver())
        let url = scratchURL(prefix: "glk-encoder-act")
        let handle = try await kit.provision(newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url),
                                             owner: OwnerCredentials(ownerIdentifier: "units-drain"),
                                             params: glkParams(estateName: "UnitsDrainEstate"), now: fixedReferenceTime)
        await kit.installSpanEncoderMaker { _, unit, _, _ in UnitPlacedEncoder(.on(unit)) }
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .neuralEngine, bulk: .gpu))
        await kit.registerSpanEncoder(UnitPlacedEncoder(.neuralEngine), for: handle)
        await kit.setModelDirectoryResolver(FixedDirectoryResolver(directory: TestScratch.directory))
        func detail() async throws -> String? {
            try await kit.drainStatuses(handle, now: fixedReferenceTime).first { $0.name == DrainStatus.spanEncodeName }?.detail
        }
        #expect(try await detail() == "model: \(EncoderModelSeed.modelID) on gpu (bulk lane, not loaded)")
        _ = await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime)
        #expect(try await detail() == "model: \(EncoderModelSeed.modelID) on gpu")
        try await kit.close(handle)
    }

    @Test("the status reports each lane's requested unit and the unit it runs on after a forced fallback")
    func statusCarriesTheEffectiveUnitAfterAFallback() async throws {
        let kit = GeniusLocusKit()
        await kit.setModelDirectoryResolver(SpyResolver())
        let url = scratchURL(prefix: "glk-encoder-act")
        let handle = try await kit.provision(newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url),
                                             owner: OwnerCredentials(ownerIdentifier: "units-status"),
                                             params: glkParams(estateName: "UnitsStatusEstate"), now: fixedReferenceTime)
        await kit.installSpanEncoderMaker { _, _, _, _ in UnitPlacedEncoder(.fallback(.cpu, reason: "no GPU")) }
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .neuralEngine, bulk: .gpu))
        await kit.registerSpanEncoder(UnitPlacedEncoder(.neuralEngine), for: handle)
        await kit.setModelDirectoryResolver(FixedDirectoryResolver(directory: TestScratch.directory))
        _ = await kit.spanEncoder(for: handle, lane: .bulk, now: fixedReferenceTime)
        let span = await kit.encoderPlacements(for: handle).filter { $0.kind == .span }
        let bulk = EncoderPlacementReport(kind: .span, lane: .bulk, modelID: EncoderModelSeed.modelID,
                                          requestedUnit: .gpu, unit: .cpu, fallbackReason: "no GPU")
        #expect(span == [
            EncoderPlacementReport(kind: .span, lane: .recall, modelID: EncoderModelSeed.modelID,
                                   requestedUnit: .neuralEngine, unit: .neuralEngine),
            bulk,
        ])
        #expect(bulk.serveLine(estateUUID: handle.estateUUID)
            == "mootx01 encoder: estate \(handle.estateUUID.uuidString.lowercased()) \(EncoderModelSeed.modelID) span bulk on cpu (requested gpu) (fallback: no GPU)")
        try await kit.close(handle)
    }
}
