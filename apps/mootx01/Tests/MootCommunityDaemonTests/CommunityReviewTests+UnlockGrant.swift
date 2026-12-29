// CommunityReviewTests+UnlockGrant.swift
//
// One behaviour's tests (A19, the unlock grant through the verified dispatcher) and
// the helpers only they use, kept whole under the 300-line test rule.

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Mootx01TestSupport
import ServingLib

// MARK: - Unlock grant through the verified dispatcher

/// A test clock the unlock-grant authority reads; tests move it to cross a
/// grant's expiry.
private final class GrantTestClock: @unchecked Sendable {
    private let lock = NSLock()
    private var current: Date
    init(_ start: Date) { current = start }
    var now: Date { lock.withLock { current } }
    func advance(by seconds: TimeInterval) { lock.withLock { current = current.addingTimeInterval(seconds) } }
}

/// A verified first-party dispatcher over a real review coordinator, its
/// Community recall authority the daemon's unlock-grant authority reading the fixture
/// `ledger` at `clock`'s time. `restricted` is the LAN session's
/// exportable-only restriction. The tool call goes through
/// `ARIA_MCPDispatcher.toolsCall`, so the review receives exactly the unlock
/// a daemon caller would.
private func grantedReviewLane(
    _ dispatch: CommunityContractDispatch, ledger: SensitivityGrantLedger,
    clock: GrantTestClock, restricted: Bool
) -> ARIA_MCPDispatcher {
    ARIA_MCPDispatcher(
        info: .init(name: "mootx01-community-grant-test", version: "1.1.0"),
        communityHandler: dispatch,
        communityRecallPolicyAuthority: FirstPartyUnlockGrantRecallPolicyAuthority(
            ledger: ledger, now: { clock.now })
    ).withVerifiedFirstPartyRequest(
        FirstPartyAuthenticatedRequest(
            sessionIdentifier: Array(repeating: restricted ? 0xB2 : 0xB1,
                                     count: FirstPartyAuthProtocol.sessionIdentifierByteCount),
            sequence: 1, body: Data(), restrictsRecallToExportable: restricted),
        identity: FirstPartyServerIdentity(
            name: "mootx01-community-grant-test", binaryVersion: "1.1.0",
            instanceIdentifier: UUID(uuidString: "A1900000-0000-0000-0000-000000000001")!,
            estateIdentifier: UUID(uuidString: "A1900000-0000-0000-0000-000000000002")!,
            descriptorGeneration: 1, credentialGeneration: 1, contractRevision: 1,
            mcpProtocolVersion: "2025-03-26"))
}

/// One community tool call through the verified dispatcher; the MCP result.
private func communityCall(_ lane: ARIA_MCPDispatcher, _ name: String, _ arguments: [String: JSONValue]) async throws -> JSONValue {
    let response = try #require(await lane.handle(JSONRPCRequest(
        id: .integer(1), method: "tools/call",
        params: .object(["name": .string(name), "arguments": .object(arguments)]))))
    guard case .result(let result) = response.payload else {
        Issue.record("\(name) did not return a result: \(response)")
        return .null
    }
    return result
}

/// Every duplicate group's record ids in a review session result.
private func duplicateGroupRecordSets(_ result: JSONValue) -> [Set<String>] {
    guard let sc = extractSC(result), case .object(let session) = sc["session"],
          case .array(let groups) = session["duplicateGroups"] else { return [] }
    return groups.compactMap { group -> Set<String>? in
        guard case .object(let fields) = group, case .array(let records) = fields["recordIDs"] else { return nil }
        return Set(records.compactMap { if case .string(let id) = $0 { id.lowercased() } else { nil } })
    }
}

/// Seed two duplicate drawers under `subject` at `sensitivity` and
/// `exportability`. A secret drawer is never public (I-22), so secret pairs
/// are seeded private.
private func seedDuplicatePair(_ estate: Estate, subject: String, contents: [String],
                               sensitivity: AdjectiveSensitivity,
                               exportability: AdjectiveExportability) async throws -> [Drawer] {
    var seeded: [Drawer] = []
    for content in contents {
        let drawer = try await estate.capture(CaptureFrame(
            content: content, channel: .typed, room: "inbox", latticeAnchor: .udc("001"),
            addedBy: "review-test-seeder", embeddingModelID: "test-model-v1",
            exportability: exportability, wing: "test", subject: subject),
            now: try await nextSeedInstant(in: estate))
        if sensitivity != .normal {
            try await estate.mutate(rowID: drawer.id, kind: .correctSensitivity(sensitivity), now: testNow)
        }
        seeded.append(drawer)
    }
    return seeded
}

/// With no live grant the owner reviews at `.elevated`: an elevated pair is
/// offered, a secret pair is not.
@Test("A19: with no live grant the owner reviews at .elevated")
func ownerReviewsAtElevatedWithNoLiveGrant() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }
    let estate = try await openEstate(at: scratch.estateURL)
    let elevated = try await seedDuplicatePair(estate, subject: "Travel plans",
        contents: ["Flights to Lisbon in May", "Hotel near the Lisbon river"], sensitivity: .elevated,
        exportability: .private_)
    _ = try await seedDuplicatePair(estate, subject: "Research notes",
        contents: ["Notes on distributed systems", "Notes from the RAFT paper"], sensitivity: .secret,
        exportability: .private_)
    let owner = grantedReviewLane(makeDispatch(scratch: scratch), ledger: SensitivityGrantLedger(),
                                  clock: GrantTestClock(testNow), restricted: false)

    let session = try await communityCall(owner, "moot_community_review_session", ["kind": .string("morning")])
    #expect(duplicateGroupRecordSets(session) == [Set(elevated.map { $0.id.lowercased() })],
            "only the elevated pair is offered: \(session)")
}

/// With a live `secret` grant the owner's session lists the secret
/// duplicates and resolves them: the older is tombstoned, the newer kept.
@Test("A19: with a live secret grant the owner lists and resolves a secret duplicate")
func ownerUnderLiveSecretGrantResolvesASecretDuplicate() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }
    let estate = try await openEstate(at: scratch.estateURL)
    _ = try await seedDuplicatePair(estate, subject: "Research notes",
        contents: ["Notes on distributed systems", "Notes from the RAFT paper"], sensitivity: .secret,
        exportability: .private_)
    let ledger = SensitivityGrantLedger()
    let clock = GrantTestClock(testNow)
    await ledger.grantSecret(now: clock.now)
    let owner = grantedReviewLane(makeDispatch(scratch: scratch), ledger: ledger, clock: clock, restricted: false)

    let session = try await communityCall(owner, "moot_community_review_session", ["kind": .string("morning")])
    let group = try #require(firstDuplicateGroup(session), "the secret pair is offered: \(session)")
    let resolved = try await communityCall(owner, "moot_community_review_resolve_duplicate", [
        "groupID": .string(group.group.uuidString), "choiceID": .string(group.choice.uuidString),
        "sessionID": .string(group.session.uuidString)])
    #expect(extractOutcome(resolved) == "applied", "got \(resolved)")

    let reread = try await openEstate(at: scratch.estateURL)
    let newest = try #require(try await storedDrawer(reread, group.records[0]))
    let older = try #require(try await storedDrawer(reread, group.records[1]))
    #expect(older.tombstonedAt != nil && older.content.isEmpty, "the older secret drawer is tombstoned")
    #expect(newest.tombstonedAt == nil && !newest.content.isEmpty, "the newer drawer is kept")
}

/// When the grant expires, the next call drops back to `.elevated`: the
/// secret pair offered under the live grant is gone from the next session.
@Test("A19: when the grant expires the next call drops back to .elevated")
func grantExpiryDropsTheOwnerBackToElevated() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }
    let estate = try await openEstate(at: scratch.estateURL)
    _ = try await seedDuplicatePair(estate, subject: "Research notes",
        contents: ["Notes on distributed systems", "Notes from the RAFT paper"], sensitivity: .secret,
        exportability: .private_)
    let ledger = SensitivityGrantLedger()
    let clock = GrantTestClock(testNow)
    await ledger.grantSecret(now: clock.now)
    let owner = grantedReviewLane(makeDispatch(scratch: scratch), ledger: ledger, clock: clock, restricted: false)

    clock.advance(by: 29 * 60)
    let live = try await communityCall(owner, "moot_community_review_session", ["kind": .string("morning")])
    #expect(firstDuplicateGroup(live) != nil, "inside the 30 minutes the secret pair is offered")
    clock.advance(by: 60)  // 30 minutes after the grant: expired (live while now < expiry)
    let expired = try await communityCall(owner, "moot_community_review_session", ["kind": .string("morning")])
    #expect(firstDuplicateGroup(expired) == nil, "after expiry the owner is back at .elevated: \(expired)")
}

/// With a live `secret` grant, a restricted LAN session (exportable-only)
/// still resolves nothing above its `.elevated` cap. The pair is
/// `.restricted` and public: a secret drawer is never public (I-22), so
/// restricted public drawers are what an exportable-only session could reach
/// if the grant lifted it, and only the sensitivity cap stands between it and
/// them. It is shown no group, and resolving the owner's group tombstones
/// nothing.
@Test("A19: under a live secret grant a restricted session resolves nothing above its cap")
func restrictedSessionUnderLiveSecretGrantResolvesNothingAboveItsCap() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }
    let estate = try await openEstate(at: scratch.estateURL)
    let seeded = try await seedDuplicatePair(estate, subject: "Research notes",
        contents: ["Notes on distributed systems", "Notes from the RAFT paper"], sensitivity: .restricted,
        exportability: .public_)
    let ledger = SensitivityGrantLedger()
    let clock = GrantTestClock(testNow)
    await ledger.grantSecret(now: clock.now)
    let dispatch = makeDispatch(scratch: scratch)
    let owner = grantedReviewLane(dispatch, ledger: ledger, clock: clock, restricted: false)
    let lan = grantedReviewLane(dispatch, ledger: ledger, clock: clock, restricted: true)

    let ownerGroup = try #require(firstDuplicateGroup(
        try await communityCall(owner, "moot_community_review_session", ["kind": .string("morning")])))
    let lanSession = try await communityCall(lan, "moot_community_review_session", ["kind": .string("morning")])
    #expect(firstDuplicateGroup(lanSession) == nil, "the restricted session is shown no restricted drawer: \(lanSession)")
    let attempt = try await communityCall(lan, "moot_community_review_resolve_duplicate", [
        "groupID": .string(ownerGroup.group.uuidString), "choiceID": .string(ownerGroup.choice.uuidString),
        "sessionID": .string(ownerGroup.session.uuidString)])
    #expect(extractOutcome(attempt) != "applied" && extractOutcome(attempt) != "partiallyApplied",
            "nothing is resolved above the cap: \(attempt)")

    let reread = try await openEstate(at: scratch.estateURL)
    for drawer in seeded {
        let after = try #require(try await reread.drawerById(rowID: drawer.id))
        #expect(after.tombstonedAt == nil && after.content == drawer.content, "the restricted drawer survives")
    }
}
