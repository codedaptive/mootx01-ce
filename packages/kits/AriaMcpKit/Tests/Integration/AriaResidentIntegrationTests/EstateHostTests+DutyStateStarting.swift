// EstateHostTests+DutyStateStarting.swift (AriaResidentIntegrationTests)
//
// The duty-state test that reads `starting` while a start is in flight. It holds
// the start open on a real Task and AsyncStream handshake, so it lives in the
// integration group (see EstateHostTests.swift).

import Foundation
import Testing
import AriaResidentTestSupport
import GeniusLocusKit
@testable import AriaResident

extension EstateHostTests {

    @Test("EstateHost duty state reads starting while its start is in flight",
          .timeLimit(.minutes(1)))
    func dutyStateStartingWhileStartIsInFlight() async throws {
        let kit = GeniusLocusKit()
        let handle = try await openHostEstate(in: kit)
        // The fact-extractor factory runs inside launch(), after start() has moved
        // the host to starting and before the start can reach running. Holding the
        // factory open holds the start in that window, the one point where
        // starting is observable.
        let (entered, enteredSignal) = AsyncStream.makeStream(of: Void.self)
        let (release, releaseSignal) = AsyncStream.makeStream(of: Void.self)
        var cfg = makeHostConfig(.caller)
        cfg.factExtractorFactory = {
            enteredSignal.yield(())
            for await _ in release { break }
            return nil
        }
        let host = EstateHost(kit: kit, handle: handle, config: cfg)
        #expect(host.dutyState == .notStarted)
        let starting = Task { try await host.start() }
        var enteredIterator = entered.makeAsyncIterator()
        _ = await enteredIterator.next()
        #expect(host.dutyState == .starting)
        releaseSignal.yield(())
        releaseSignal.finish()
        try await starting.value
        #expect(host.dutyState == .running)
        _ = await host.stop()
        #expect(host.dutyState == .stopped)
    }
}
