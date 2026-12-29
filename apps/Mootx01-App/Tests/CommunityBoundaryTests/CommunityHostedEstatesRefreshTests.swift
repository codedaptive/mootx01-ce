import AriaMCPWire
import Foundation
import MootCommunityGateway
@testable import MootCommunityUI
import Testing

/// Pins SPEC §10.1 "Refresh": a reconnect clears the hosted-estates listing, and a
/// reply from a discarded connection never publishes into it.
@Suite("Community hosted estates refresh across reconnects")
struct CommunityHostedEstatesRefreshTests {
    @MainActor
    @Test func staleReplyFromDiscardedConnectionIsDropped() async throws {
        let staleGate = RefreshGate()
        let connector = SequencedConnector(steps: [
            ConnectStep(caller: refreshCaller(listing: ["stale"], gate: staleGate)),
            ConnectStep(caller: refreshCaller(listing: ["fresh"], gate: nil)),
        ])
        let model = makeRefreshModel(connector: connector)

        let first = Task { await model.start() }
        try await staleGate.waitUntilHeld()

        await model.start()
        let fresh = try HostedEstatesReader.decode(result: refreshFixture(["fresh"])).get()
        #expect(model.hostedEstates == .loaded(fresh))

        await staleGate.release()
        await first.value
        #expect(model.hostedEstates == .loaded(fresh))
    }

    @MainActor
    @Test func startClearsListingBeforeNewConnectionAnswers() async throws {
        let connectGate = RefreshGate()
        let connector = SequencedConnector(steps: [
            ConnectStep(caller: refreshCaller(listing: ["first"], gate: nil)),
            ConnectStep(caller: refreshCaller(listing: ["second"], gate: nil), gate: connectGate),
        ])
        let model = makeRefreshModel(connector: connector)

        await model.start()
        let first = try HostedEstatesReader.decode(result: refreshFixture(["first"])).get()
        #expect(model.hostedEstates == .loaded(first))

        let reconnect = Task { await model.start() }
        try await connectGate.waitUntilHeld()
        #expect(model.hostedEstates == .notLoaded)

        await connectGate.release()
        await reconnect.value
        let second = try HostedEstatesReader.decode(result: refreshFixture(["second"])).get()
        #expect(model.hostedEstates == .loaded(second))
    }

    /// Before start() there is no bridge, so a refresh leaves the listing not-loaded.
    @MainActor
    @Test func refreshBeforeStartLeavesEstatesNotLoaded() async {
        let connector = SequencedConnector(steps: [
            ConnectStep(caller: refreshCaller(listing: ["unused"], gate: nil)),
        ])
        let model = makeRefreshModel(connector: connector)

        await model.refreshHostedEstates()
        #expect(model.hostedEstates == .notLoaded)
    }

    /// Two refreshes overlap on one connection. The first is held in flight, the second
    /// completes with listing B, and then the first is released with listing A. The
    /// listing from the newer request must remain.
    @MainActor
    @Test func overlappingRefreshesOnOneConnectionKeepTheNewestListing() async throws {
        let gate = RefreshGate()
        let transport = OverlappingHostedTransport(heldListing: ["estate-a"], laterListing: ["estate-b"])
        let connector = SequencedConnector(steps: [ConnectStep(caller: refreshCaller(transport: transport))])
        let model = makeRefreshModel(connector: connector)
        await model.start()
        let newest = try HostedEstatesReader.decode(result: refreshFixture(["estate-b"])).get()

        await transport.holdNextHostedEstatesRequest(at: gate)
        let first = Task { await model.refreshHostedEstates() }
        try await gate.waitUntilHeld()

        await model.refreshHostedEstates()
        #expect(model.hostedEstates == .loaded(newest))

        await gate.release()
        await first.value
        #expect(model.hostedEstates == .loaded(newest))
    }

    @MainActor
    private func makeRefreshModel(connector: SequencedConnector) -> CommunityAppModel {
        CommunityAppModel(connector: connector, setupService: RefreshLifecycle(), captureService: UnavailableCommunityCaptureService(), reviewPort: FakeReviewPort(), obsidianPort: FakeObsidianPort(), transferPort: FakeTransferPort(), lanPort: FakeLANPort())
    }
}
