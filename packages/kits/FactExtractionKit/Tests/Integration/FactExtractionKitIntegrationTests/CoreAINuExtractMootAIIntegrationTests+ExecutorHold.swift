import FactExtractionKit
import FactExtractionKitTestSupport
import Foundation
#if canImport(Darwin)
import Darwin
#endif
@testable import ModelRuntimeKit
import Testing
@testable import FactExtractionKitProviders

#if os(macOS)
/// The memory sample does not wait on the extractor's actor: the runtime's
/// sampler reads the worker's memory while a request holds the extractor busy.
/// The actor is held by a synchronous method that blocks its executor until a
/// gate opens; the sample must return before the test opens that gate. With no
/// memory owner registered yet the sample is nil. The 5 s ceiling only bounds
/// the failing path: if the sample waits on the held actor, the ceiling opens
/// the gate so the test ends, and the opener it records fails the test.
///
/// This test holds the extractor actor to prove `workerResidentBytes` bypasses
/// the actor's isolation boundary via `nonisolated`.
@Test("the worker's memory sample returns while the extractor's actor is held")
func workerResidentBytesReturnsWhileTheActorIsHeld() async throws {
    let root = try tinyScratch()
    defer { try? FileManager.default.removeItem(at: root) }
    // No request is sent, so the child is never started; a child that would only drain stdin is enough.
    let extractor = try tinyClient(over: try scriptedMootAI("exec /bin/cat > /dev/null", file: root), root: root)
    let gate = ExecutorGate()
    var hold: Task<Void, Never>?
    await withCheckedContinuation { entered in
        hold = offPoolTask { await extractor.holdExecutor(entered: entered, gate: gate.semaphore) }
    }
    // The actor is now held. The ceiling exists only so a sample that waits on it cannot hang the suite.
    let ceiling = Task {
        guard (try? await Task.sleep(for: .seconds(5))) != nil else { return }
        _ = gate.open(by: "ceiling")
    }
    let sampled = await extractor.workerResidentBytes()
    ceiling.cancel()
    let opener = gate.open(by: "test")
    await hold?.value
    #expect(opener == "test", "the sample waited on the held actor until the 5 s ceiling opened the gate")
    #expect(sampled == nil)
}
#endif
