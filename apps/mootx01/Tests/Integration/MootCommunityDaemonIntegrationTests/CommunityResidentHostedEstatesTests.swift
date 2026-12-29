// CommunityResidentHostedEstatesTests.swift
//
// The resident's hosted-estates listing, served through the shipped composition.
//
// The resident is community-only. Its dispatcher has no GeniusLocusKit tooling,
// so `mootx01/host/hosted-estates` on its first-party lane is answered from the
// host roster and the kit alone (the `estateKit` branch of HTTPServer's hosted
// estates result). These tests drive `AriaResident.runResidentDaemon` with the
// `serve` closure that `CommunityResidentMain.residentServe` returns: the closure
// runProduction hands the runner. The listener is pre-bound on port 0 the way
// runProduction step 1 binds 4242, and its fd is the `listenFD`. Nothing here
// builds the resident's HTTPServer by hand. The roster is observed by a wrapper
// that records what the runner passes in and then calls the shipped closure.
//
// The reference is a tooling HTTPServer over the same estate and the same roster.
// Its GET /api/admin/estates body is the oracle the first-party listing must equal
// field for field.
//
// Duty state moves (notStarted -> running) while the runner starts its hosts, so
// the comparisons take settled reads: the duty state must hold across a round, and
// every listing in that round must name it. The loop is bounded; a duty state that
// never settles fails the test.
//
// This file holds the suite and its two tests. The fixtures it uses live beside it in
// CommunityResidentHostedEstatesLaneFixtures.swift, ...Wire.swift, ...ReplyParsing.swift,
// ...ResidentStart.swift, ...Scopes.swift and ...SettledReads.swift.

#if canImport(Security)
import Testing
import Foundation
#if canImport(Darwin)
import Darwin
#endif
import GeniusLocusKit
import AriaResident
import MootDaemonProvider
@testable import AriaMCP
@testable import MootCommunityDaemon

// MARK: - Suite

@Suite("Community resident hosted estates")
struct CommunityResidentHostedEstatesTests {

    // slow: end-to-end product validation (live estate, FDC build)
    @Test("resident first-party lane lists its one rostered estate", .timeLimit(.minutes(1)))
    func firstPartyListingNamesTheRosteredEstate() async throws {
        try await withHostedResident { resident in
            let session = try await handshake(resident.auth, descriptor: resident.descriptor)
            var sequence: UInt64 = 1
            let reads = try await settledReads(resident, session: session, referencePort: nil, sequence: &sequence)

            // The roster the runner handed the shipped closure: one host, the default.
            let roster = await resident.recorder.roster
            try #require(!roster.isEmpty, "the runner must hand its serve closure the host roster")
            try #require(roster.count == 1, "a one-estate resident has one host; got \(roster.count)")
            #expect(roster[0].handle == resident.handle)

            // The reply: sealed, id echoed, a result and no error.
            expectSealed(reads.hostedReply, session: session, sequence: reads.hostedSequence)
            let envelope = try #require(jsonObject(replyBody(reads.hostedReply)))
            #expect(envelope["id"] as? Int == 1)
            #expect(envelope["error"] == nil)

            // The result is exactly the hosted listing, with one row (R-130).
            let object = try #require(hostedResultObject(reads.hostedReply))
            #expect(Set(object.keys) == ["hosted"], "the result must be exactly the hosted listing")
            let decoded = try #require(listing(from: object))
            try #require(decoded.hosted.count == 1, "one estate, one row; got \(decoded.hosted.count)")

            let row = decoded.hosted[0]
            #expect(row.estateUUID == resident.handle.estateUUID.uuidString)
            #expect(row.estateName == resident.handle.estateName)
            #expect(row.kind == "GLK")
            #expect(row.backend == "SQLite")
            #expect(row.mountState == "mounted")
            // reads.duty is the roster host's duty state at the settled round: the
            // reply was checked against the live value before and after it.
            #expect(row.dutyState == reads.duty, "the row carries the roster host's duty state")
        }
    }

    // slow: end-to-end product validation (live estate, FDC build)
    @Test("resident hosted-estates equals GET /api/admin/estates field for field", .timeLimit(.minutes(1)))
    func firstPartyListingEqualsAdminEstatesFieldForField() async throws {
        try await withHostedResident { resident in
            let session = try await handshake(resident.auth, descriptor: resident.descriptor)
            var sequence: UInt64 = 1

            // One answered request makes the runner's roster visible: the shipped
            // server answers only after the closure has recorded it.
            let warm = await exchange(
                port: resident.port,
                raw: firstPartyRequest(session: session, sequence: sequence, body: hostedBody(id: 1))
            )
            sequence += 1
            try #require(statusCode(warm) == 200, "the resident must answer once it serves")
            let roster = await resident.recorder.roster
            try #require(roster.count == 1, "a one-estate resident has one host; got \(roster.count)")

            try await withReferenceServer(kit: resident.kit, handle: resident.handle, roster: roster) { referencePort in
                let reads = try await settledReads(
                    resident, session: session, referencePort: referencePort, sequence: &sequence
                )
                expectSealed(reads.hostedReply, session: session, sequence: reads.hostedSequence)

                let hostedObject = try #require(hostedResultObject(reads.hostedReply))
                let hostedRows = try #require(hostedObject["hosted"] as? [[String: Any]])
                let hosted = try #require(listing(from: hostedObject))

                #expect(statusCode(reads.adminReply) == 200, "the reference admin listing must be answered 200")
                let adminObject = try #require(jsonObject(replyBody(reads.adminReply)))
                let adminRows = try #require(adminObject["hosted"] as? [[String: Any]])
                let admin = try #require(listing(from: adminObject))

                // Top-level key sets, then the listings, then each row's key set.
                #expect(Set(hostedObject.keys) == ["hosted"], "the first-party result has the hosted key only")
                #expect(Set(adminObject.keys) == ["hosted"], "the admin body has the hosted key only")
                #expect(hosted == admin,
                        "the first-party listing must equal GET /api/admin/estates field for field")
                try #require(hostedRows.count == 1 && adminRows.count == 1,
                             "both listings must carry the one estate; first-party \(hostedRows.count), admin \(adminRows.count)")
                let shapeKeys = try shapeFixtureEntryKeys()
                #expect(Set(hostedRows[0].keys) == Set(adminRows[0].keys),
                        "entry keys must match the admin listing; got \(Set(hostedRows[0].keys).sorted())")
                #expect(Set(hostedRows[0].keys) == shapeKeys,
                        "entry keys must be exactly the shape fixture's entryKeys")

                // The resident is community-only: its own admin route is absent.
                let ownAdmin = await exchange(port: resident.port, raw: adminEstatesRequest())
                #expect(statusCode(ownAdmin) == 404,
                        "the community-only resident has no GET /api/admin/estates; got \(String(describing: statusCode(ownAdmin)))")
            }
        }
    }

}
#endif
