import Foundation
import Testing
import AriaResidentTestSupport
import GeniusLocusKit
@testable import AriaResident

private actor StartGate {
    var entered = false
    var returned = false
    var released = false
    var servedBeforeReturn = false

    func wait() async {
        entered = true
        let deadline = ContinuousClock.now + .seconds(10)
        while !released && ContinuousClock.now < deadline {
            try? await Task.sleep(for: .milliseconds(10))
        }
        returned = true
    }

    func serve() async {
        let deadline = ContinuousClock.now + .seconds(10)
        while !entered && ContinuousClock.now < deadline {
            try? await Task.sleep(for: .milliseconds(10))
        }
        servedBeforeReturn = entered && !returned
        released = true
    }
}

extension EstateHostTests {
    @Test("T10 caller serve enters before the host start finishes", .timeLimit(.minutes(1)))
    func T10ServeBeforeHostStartFinishes() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        let gate = StartGate()
        var config = residentConfig()
        config.factExtractorFactory = {
            await gate.wait()
            return nil
        }

        try await AriaResident.runResidentDaemon(
            dispatcher: makeDispatcher(kit, handle), kit: kit, handle: handle,
            config: config,
            now: Date(timeIntervalSince1970: 1_700_000_000),
            connectionSecret: nil,
            serve: { _ in await gate.serve() })

        #expect(await gate.servedBeforeReturn)
    }
}
