import AriaMCPWire
import Foundation
import MootCommunityGateway
@testable import MootCommunityUI
import Testing

@Suite("Community hosted estates presentation")
struct CommunityHostedEstatesTests {
    @Test(arguments: ["mounted", "quiesced", "draining", "closed", "unmounted", "bogus"], ["notStarted", "starting", "running", "stopped", "unhosted", "bogus"])
    func everyMountDutyPairHasHumanLabels(mount: String, duty: String) {
        let mountLabel = CommunityHostedEstatesPresentation.mountLabel(HostedEstateMountState(wireValue: mount))
        let dutyLabel = CommunityHostedEstatesPresentation.dutyLabel(HostedEstateDutyState(wireValue: duty))
        #expect(!mountLabel.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
        #expect(!dutyLabel.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty)
        #expect(mountLabel.lowercased() != mount.lowercased())
        #expect(dutyLabel.lowercased() != duty.lowercased())
        #expect(!mountLabel.lowercased().contains("bogus"))
        #expect(!dutyLabel.lowercased().contains("bogus"))
    }

    @Test func accessibilityNamesOnlyDefaultRowAsDefault() throws {
        let listing = try HostedEstatesReader.decode(result: hostedFixture()).get()
        let row = try #require(listing.estates.first)
        let badge = CommunityHostedEstatesPresentation.defaultBadge
        #expect(!badge.isEmpty)
        let defaultLabel = CommunityHostedEstatesPresentation.rowAccessibilityLabel(row, isDefault: true)
        let ordinaryLabel = CommunityHostedEstatesPresentation.rowAccessibilityLabel(row, isDefault: false)
        #expect(defaultLabel.localizedCaseInsensitiveContains(badge))
        #expect(!ordinaryLabel.localizedCaseInsensitiveContains(badge))
        #expect(defaultLabel.localizedCaseInsensitiveContains("default"))
        #expect(!ordinaryLabel.localizedCaseInsensitiveContains("default"))
        #expect(defaultLabel.contains(row.estateName))
        #expect(ordinaryLabel.contains(row.estateName))
    }

    @MainActor
    @Test func refreshLoadsHostedEstatesInWireOrder() async throws {
        let model = makeModel(fail: false)
        await model.start()
        await model.refreshHostedEstates()
        guard case .loaded(let listing) = model.hostedEstates else {
            Issue.record("Hosted estates did not load through admitted caller")
            return
        }
        #expect(listing.estates.map(\.estateUUID) == ["z", "closed", "a"])
        #expect(listing.defaultEstate?.estateUUID == "z")
    }

    @MainActor
    @Test func refreshFailureBecomesUnavailable() async {
        let model = makeModel(fail: true)
        await model.start()
        await model.refreshHostedEstates()
        #expect(model.hostedEstates == .unavailable(.rpcError(code: -32001)))
    }

    /// One wording: Community's labels and default badge are the reference wording, so
    /// each must equal the Community strings table entry for its key.
    @Test func communityLabelsAndBadgeMatchTheStringsTable() throws {
        let table = try communityStrings()
        let mountCases: [(HostedEstateMountState, String)] = [
            (.mounted, "hosted.estates.mount.mounted"),
            (.quiesced, "hosted.estates.mount.quiesced"),
            (.draining, "hosted.estates.mount.draining"),
            (.closed, "hosted.estates.mount.closed"),
            (.unmounted, "hosted.estates.mount.unmounted"),
            (.unrecognized("bogus"), "hosted.estates.mount.unknown"),
        ]
        for (state, key) in mountCases {
            let expected = try #require(table[key], "Localizable.strings has no \(key)")
            let actual = CommunityHostedEstatesPresentation.mountLabel(state)
            #expect(actual == expected, "\(key): Community shows \"\(actual)\", table says \"\(expected)\"")
        }
        let dutyCases: [(HostedEstateDutyState, String)] = [
            (.notStarted, "hosted.estates.duty.notstarted"),
            (.starting, "hosted.estates.duty.starting"),
            (.running, "hosted.estates.duty.running"),
            (.stopped, "hosted.estates.duty.stopped"),
            (.unhosted, "hosted.estates.duty.unhosted"),
            (.unrecognized("bogus"), "hosted.estates.duty.unknown"),
        ]
        for (state, key) in dutyCases {
            let expected = try #require(table[key], "Localizable.strings has no \(key)")
            let actual = CommunityHostedEstatesPresentation.dutyLabel(state)
            #expect(actual == expected, "\(key): Community shows \"\(actual)\", table says \"\(expected)\"")
        }
        let badgeExpected = try #require(table["hosted.estates.default"], "Localizable.strings has no hosted.estates.default")
        let badgeActual = CommunityHostedEstatesPresentation.defaultBadge
        #expect(badgeActual == badgeExpected, "hosted.estates.default: Community shows \"\(badgeActual)\", table says \"\(badgeExpected)\"")
    }

    @MainActor
    private func makeModel(fail: Bool) -> CommunityAppModel {
        let contract = FirstPartyProviderClientContract.current
        let caller = MootCaller(transport: HostedTransport(fail: fail), serverName: DaemonContract.serverName,
            estateIdentity: hostedIdentity,
            firstPartyProviderCompatibility: FirstPartyProviderCompatibility(contractVersion: contract.contractVersion, ariaSupportedVersion: contract.ariaSupportedVersion, capabilityDigest: contract.capabilityDigest))
        let connector = HostedConnector(caller: caller)
        return CommunityAppModel(connector: connector, setupService: HostedLifecycle(), captureService: UnavailableCommunityCaptureService(), reviewPort: FakeReviewPort(), obsidianPort: FakeObsidianPort(), transferPort: FakeTransferPort(), lanPort: FakeLANPort())
    }
}
