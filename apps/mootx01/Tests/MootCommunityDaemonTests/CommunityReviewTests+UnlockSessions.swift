// CommunityReviewTests+UnlockSessions.swift
//
// Review-family endpoint tests (LOCUSKIT_SPEC § B-8c): sessions kept per caller unlock,
// apply under a narrower unlock, and resolve after a drawer is raised out of the unlock.

import Testing
import Foundation
import GeniusLocusKit
@testable import MootCommunityDaemon
@testable import AriaMCP
import LocusKit
import PersistenceKit
import PersistenceKitSQLite
import Mootx01TestSupport

/// Review sessions are kept per caller unlock: a restricted
/// caller opening the morning review first does not block the owner's
/// morning review over drawers it cannot see. The owner (`.elevated`, any
/// exportability) then opens its own morning session, resolves a pair of
/// private normal duplicates (`applied`), and completes it; the restricted
/// caller's dashboard never names the owner's session and its complete of
/// the owner's session id is refused.
@Test("B-8c: review sessions are kept per caller unlock; a restricted caller neither blocks nor completes the owner's")
func reviewSessionsAreKeptPerUnlock() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }
    let estate1 = try await openEstate(at: scratch.estateURL)
    for content in ["Notes on distributed systems", "Notes from the RAFT paper"] {
        _ = try await seedDrawer(in: estate1, subject: "Research notes", content: content)
    }
    let restricted = CommunityReviewUnlock(maximumSensitivity: .elevated, exportableOnly: true)
    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)

    #expect(firstDuplicateGroup(
        await coordinator.reviewSession(kind: .morning, unlock: restricted, now: testNow)) == nil,
        "the private duplicates are hidden from the restricted caller")
    let owner = try #require(firstDuplicateGroup(
        await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)))
    let resolved = await coordinator.resolveDuplicate(
        groupID: owner.group, choiceID: owner.choice, sessionID: owner.session,
        unlock: testUnlock, now: testNow)
    #expect(extractOutcome(resolved) == "applied", "the owner's review is not blocked: \(resolved)")

    let restrictedDash = await coordinator.dashboard(unlock: restricted)
    #expect(!"\(restrictedDash)".contains(owner.session.uuidString.lowercased()),
            "the restricted dashboard never names the owner's session")
    let stolen = await coordinator.completeSession(sessionID: owner.session, unlock: restricted, now: testNow)
    #expect(extractOutcome(stolen) == "refused", "the restricted caller cannot complete the owner's session")
    let completed = await coordinator.completeSession(sessionID: owner.session, unlock: testUnlock, now: testNow)
    #expect(extractOutcome(completed) == "completed")
}

/// The apply and reverse endpoints read through the caller's unlock too: an
/// action of the owner's session, applied by a restricted caller that cannot
/// see its drawers, is not applied.
@Test("B-8c: apply under a narrower unlock does not act on the owner's session")
func applyUnderANarrowerUnlockIsNotApplied() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }
    let estate1 = try await openEstate(at: scratch.estateURL)
    for content in ["Notes on distributed systems", "Notes from the RAFT paper"] {
        _ = try await seedDrawer(in: estate1, subject: "Research notes", content: content)
    }
    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)
    let sessionResult = await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)
    guard let sc = extractSC(sessionResult), case .object(let session) = sc["session"],
          case .string(let sessionIDStr) = session["id"], let sessionID = UUID(uuidString: sessionIDStr),
          case .array(let actions) = session["actions"], case .object(let action0)? = actions.first,
          case .string(let actionIDStr) = action0["id"], let actionID = UUID(uuidString: actionIDStr)
    else {
        Issue.record("the owner's session has no action: \(sessionResult)")
        return
    }
    let restricted = CommunityReviewUnlock(maximumSensitivity: .elevated, exportableOnly: true)
    let applied = await coordinator.applyAction(actionID: actionID, sessionID: sessionID,
                                                unlock: restricted, now: testNow)
    #expect(extractOutcome(applied) != "applied", "got \(applied)")
    // Applied by the owner, the action cannot be reversed by the restricted caller.
    let ownerApplied = await coordinator.applyAction(actionID: actionID, sessionID: sessionID,
                                                     unlock: testUnlock, now: testNow)
    #expect(extractOutcome(ownerApplied) == "applied", "got \(ownerApplied)")
    let reversed = await coordinator.reverseAction(actionID: actionID, sessionID: sessionID, unlock: restricted)
    #expect(extractOutcome(reversed) == "refused", "got \(reversed)")
    let ownerReversed = await coordinator.reverseAction(actionID: actionID, sessionID: sessionID, unlock: testUnlock)
    #expect(extractOutcome(ownerReversed) == "applied", "the owner can still reverse it: \(ownerReversed)")
}

/// A resolution after an older duplicate was raised out of the caller's
/// unlock (ARIA_MCP_SPEC § 12.4): the drawer leaves the filtered set, so the
/// group id no longer validates and the call answers refused(action-refused);
/// the raised drawer keeps its content.
@Test("B-8c: resolve after an older drawer was raised out of the unlock is refused, nothing tombstoned")
func resolveAfterADrawerIsRaisedOutOfTheUnlockIsRefused() async throws {
    let scratch = try ReviewScratch()
    defer { scratch.remove() }
    let estate1 = try await openEstate(at: scratch.estateURL)
    for content in ["Notes on distributed systems", "Notes from the RAFT paper"] {
        _ = try await seedDrawer(in: estate1, subject: "Research notes", content: content)
    }
    let coordinator = CommunityReviewCoordinator(host: scratch.host, layoutURL: scratch.layoutURL)
    let group = try #require(firstDuplicateGroup(
        await coordinator.reviewSession(kind: .morning, unlock: testUnlock, now: testNow)))
    let olderID = try #require(try await storedDrawer(estate1, group.records[1])?.id)
    try await estate1.mutate(rowID: olderID, kind: .correctSensitivity(.restricted), now: testNow)

    let resolved = await coordinator.resolveDuplicate(
        groupID: group.group, choiceID: group.choice, sessionID: group.session,
        unlock: testUnlock, now: testNow)
    #expect(extractOutcome(resolved) == "refused", "got \(resolved)")
    #expect(extractSC(resolved)?["reason"] == .string("action-refused"))
    let reread = try await openEstate(at: scratch.estateURL)
    let older = try #require(try await reread.drawerById(rowID: olderID))
    #expect(older.tombstonedAt == nil && !older.content.isEmpty, "the raised drawer is not tombstoned")
}
