import Testing
import Foundation
import LocusKit
import CorpusKit
import CorpusKitProviders
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

private struct MakerCall: Equatable {
    let modelID: String
    let unit: ComputePlacement.Unit
    let directory: URL
    let batch: Int?
}

private final class MakerCalls: @unchecked Sendable {
    private let lock = NSLock()
    private var calls: [MakerCall] = []
    var all: [MakerCall] { lock.withLock { calls } }
    func record(_ call: MakerCall) { lock.withLock { calls.append(call) } }
}

@Suite("Encoder makers — the install points every lane builds through", .serialized, .scratchDirectory)
struct EncoderMakerInstallTests {

    private static let directory = URL(fileURLWithPath: "/models/installed-maker", isDirectory: true)

    private func provision(_ kit: GeniusLocusKit, _ name: String) async throws -> EstateHandle {
        let url = scratchURL(prefix: "glk-encoder-maker")
        return try await kit.provision(newDatabase: try newEstateDatabase(at: url), storage: try sqliteStorageAt(url),
                                       owner: OwnerCredentials(ownerIdentifier: name),
                                       params: glkParams(estateName: name), now: fixedReferenceTime)
    }

    @Test("the span maker receives the lane's spec, unit, probed directory and batch",
          arguments: [(EncoderLane.recall, ComputePlacement.Unit.gpu), (.bulk, .cpu)])
    func installSpanEncoderMaker(lane: EncoderLane, unit: ComputePlacement.Unit) async throws {
        let kit = GeniusLocusKit()
        let calls = MakerCalls()
        await kit.setModelDirectoryResolver(FixedDirectoryResolver(directory: Self.directory))
        await kit.setTestEncoderBatchRead { _ in 24 }
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .cpu))
        await kit.installSpanEncoderMaker { spec, unit, directory, batch in
            calls.record(MakerCall(modelID: spec.modelID, unit: unit, directory: directory, batch: batch))
            return ScriptedSpanEncoder(spec: spec, placement: .on(unit))
        }
        let handle = try await provision(kit, "maker-span-\(lane.rawValue)")
        #expect(await kit.spanEncoder(for: handle, lane: lane, now: fixedReferenceTime) != nil)
        #expect(calls.all.filter { $0.unit == unit }
            == [MakerCall(modelID: "arctic-embed-s-w60", unit: unit, directory: Self.directory, batch: 24)])
        try await kit.close(handle)
    }

    @Test("with no maker installed, or the maker uninstalled, no maker is called, no encoder is registered and the lane is not dead")
    func noMakerInstalledNoMakerCallAndLaneNotDead() async throws {
        let empty = TestScratch.directory.appendingPathComponent("empty-model-\(UUID().uuidString)", isDirectory: true)
        try FileManager.default.createDirectory(at: empty, withIntermediateDirectories: true)
        let kit = GeniusLocusKit()
        let calls = MakerCalls()
        await kit.setModelDirectoryResolver(FixedDirectoryResolver(directory: empty))
        await kit.installSpanEncoderMaker { spec, unit, directory, batch in
            calls.record(MakerCall(modelID: spec.modelID, unit: unit, directory: directory, batch: batch))
            return ScriptedSpanEncoder(spec: spec)
        }
        await kit.installSpanEncoderMaker(nil)
        let handle = try await provision(kit, "maker-none")
        #expect(calls.all.isEmpty)
        #expect(await kit.registeredSpanEncoder(for: handle) == nil)
        #expect(await kit.spanEncoderLaneDeadCause(for: handle) == nil)
        try await kit.close(handle)
    }

#if MOOTX01_CROSS_ENCODER
    @Test("the pair maker receives the lane's unit and the probed directory",
          arguments: [(EncoderLane.recall, ComputePlacement.Unit.gpu), (.bulk, .cpu)])
    func installPairScorerMaker(lane: EncoderLane, unit: ComputePlacement.Unit) async throws {
        let kit = GeniusLocusKit()
        let calls = MakerCalls()
        await kit.setModelDirectoryResolver(FixedDirectoryResolver(directory: Self.directory))
        await kit.setEncoderComputeUnits(EncoderComputeUnits(compute: .gpu, bulk: .cpu))
        await kit.installPairScorerMaker { profile, unit, directory in
            calls.record(MakerCall(modelID: profile.modelID, unit: unit, directory: directory, batch: nil))
            return FakePairScorer(favored: "", log: ScoreLog(), failing: false)
        }
        let handle = try await provision(kit, "maker-pair-\(lane.rawValue)")
        guard case .loaded = await kit.pairScorer(profile: .minilmL6, for: handle, now: fixedReferenceTime, lane: lane) else {
            Issue.record("the maker's scorer must load"); return
        }
        #expect(calls.all == [MakerCall(modelID: "ms-marco-minilm-l6-cross-v1", unit: unit, directory: Self.directory, batch: nil)])
        try await kit.close(handle)
    }
#endif
}
