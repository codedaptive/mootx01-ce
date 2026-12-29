// CommunityResidentHostedEstatesSettledReads.swift
//
// Settled-read rounds: the duty state must hold across a round and every listing must name it.
// Shared by the CommunityResidentHostedEstatesTests files.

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

/// Ways the settled-read loop can end without a settled round.
private enum HostedTestError: Error {
    case didNotSettle(String)
}

// MARK: - Settled reads

/// One round of reads: the first-party listing, and the reference admin body when a
/// reference is given. `duty` is the roster host's duty state the round settled on.
struct SettledReads {
    let hostedReply: String?
    let hostedSequence: UInt64
    let adminReply: String?
    let duty: String
}

/// Whether one round's listings agree with each other and with the duty state the
/// round settled on.
private func agrees(_ reads: SettledReads, referenced: Bool) -> Bool {
    guard statusCode(reads.hostedReply) == 200,
          let hostedObject = hostedResultObject(reads.hostedReply),
          let hosted = listing(from: hostedObject),
          hosted.hosted.first?.dutyState == reads.duty else { return false }
    guard referenced else { return true }
    guard statusCode(reads.adminReply) == 200,
          let adminObject = jsonObject(replyBody(reads.adminReply)),
          let admin = listing(from: adminObject) else { return false }
    return admin == hosted
}

/// Repeat rounds until one settles. A round reads the duty state, sends the
/// first-party request (and the reference admin GET when `referencePort` is given),
/// then reads the duty state again. A round counts only when the two duty reads agree
/// and every listing names that state, so no reply can have seen a different state.
func settledReads(
    _ resident: HostedResident,
    session: HostedSession,
    referencePort: UInt16?,
    sequence: inout UInt64
) async throws -> SettledReads {
    // Five seconds bounds failure to settle, not the pace of successful rounds.
    let deadline = ContinuousClock.now.advanced(by: .seconds(5))
    while ContinuousClock.now < deadline {
        let before = await resident.recorder.roster.first?.dutyState
        let hostedSequence = sequence
        sequence += 1
        let hostedReply = await exchange(
            port: resident.port,
            raw: firstPartyRequest(session: session, sequence: hostedSequence, body: hostedBody(id: 1))
        )
        var adminReply: String?
        if let referencePort {
            adminReply = await exchange(port: referencePort, raw: adminEstatesRequest())
        }
        let after = await resident.recorder.roster.first?.dutyState
        guard let settled = after, before == settled else {
            await Task.yield()
            continue
        }
        let reads = SettledReads(
            hostedReply: hostedReply,
            hostedSequence: hostedSequence,
            adminReply: adminReply,
            duty: settled.rawValue
        )
        if agrees(reads, referenced: referencePort != nil) {
            return reads
        }
        await Task.yield()
    }
    throw HostedTestError.didNotSettle("no round settled within 5 seconds")
}
#endif
