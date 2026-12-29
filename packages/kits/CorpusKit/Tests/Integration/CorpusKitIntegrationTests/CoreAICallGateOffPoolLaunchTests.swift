import Foundation
import Testing
import CorpusKit
@testable import CorpusKitProviders
import CorpusKitTestSupport

@Suite("Core AI call gate offPool launch")
struct CoreAICallGateOffPoolLaunchTests {
    @Test("an offPool load keeps its probe alive while the op runs")
    func liveGateProbeSeesLaunch() async throws {
        let started = Latch()
        let release = Latch()
        let watch = ProbeWatch()
        let load = Task { try await CoreAICallGate.offPool(watch.op(holding: release, started: started)) }
        await started.wait()
        #expect(watch.isAlive)
        await release.open()
        #expect(try await load.value == 2)
    }
}
