import Testing
import AriaResidentTestSupport
import GeniusLocusKit
@testable import AriaResident

extension EstateHostTests {
    @Test("A frozen host launches no derived accelerator rebuild", .timeLimit(.minutes(1)))
    func frozenHostDoesNotLaunchAccelerator() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        var config = makeHostConfig(.caller)
        config.launchesDerivedAccelerators = true
        config.frozen = true
        let host = EstateHost(kit: kit, handle: handle, config: config)

        try await host.start()
        #expect(await host.acceleratorTask == nil)
        _ = await host.stop()
    }
}
