// The v2 mutation `moot_review_tunnel` and its tunnel helpers.

import AriaMCPWire
import Foundation
import GeniusLocusKit
import LocusKit
import ServingLib
import SubstrateTypes

extension AriaV2MemoryMutations {
    public func review(_ request: AriaV2ReviewTunnelRequest) async throws -> JSONValue {
        try validateEstate(request.estateID)
        let reviewerID = context.callerID.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
            ? context.serverIdentity
            : context.callerID
        let isUserReviewer = AriaV2MemoryUserOnlyGate.isTrustedUser(context)
        guard request.decision != .accept || isUserReviewer else {
            return AriaV2MemoryUserOnlyGate.envelope(
                tool: "moot_review_tunnel", AriaV2MemoryUserOnlyGate.activationRefusal())
        }
        let tunnelID = id(request.tunnelID)
        let reviewArguments: JSONValue = .object([
            "tunnel_id": .string(tunnelID), "decision": .string(request.decision.rawValue),
        ])
        do {
            var storedTunnel: Tunnel?
            for candidate in LocusID.spellings(request.tunnelID) where storedTunnel == nil {
                storedTunnel = try await kit.getTunnel(in: handle, id: candidate)
            }
            // Two-part tunnel gate: refuse when the tunnel's own sensitivity exceeds
            // the ceiling, then check each non-nil endpoint. An endpoint is read in
            // every spelling (LocusID.spellings) and matched by LocusID.key, so an
            // endpoint spelled unlike its drawer still resolves. The review refuses
            // when an endpoint resolves to no row, when the read throws, or when the
            // drawer is above the ceiling (or not public to an exportable-only
            // caller): missing and above-ceiling endpoints get the same
            // mutation_unavailable refusal (Spec §12.4). A nil endpoint passes
            // through (room-level connection, no drawer to check). A nonexistent
            // tunnel (storedTunnel == nil) is not gated here: the lower call throws
            // and the outer catch returns the same mutation_unavailable refusal.
            if let tunnel = storedTunnel {
                guard tunnel.adjectiveSensitivity.rawValue <= context.maximumSensitivity.rawValue,
                      !context.exportableOnly || tunnelExportability(tunnel) == .public_ else {
                    return unavailable("moot_review_tunnel")
                }
                for endpointID in [tunnel.sourceDrawerId, tunnel.targetDrawerId].compactMap({ $0 }) {
                    let endpointKey = LocusID.key(endpointID)
                    let rows: [Drawer]
                    do {
                        rows = try await kit.getDrawers(
                            in: handle, ids: LocusID.spellings(endpointID), hydrationLevel: .bitmapOnly)
                    } catch {
                        return unavailable("moot_review_tunnel")
                    }
                    guard let endpoint = rows.first(where: { LocusID.key($0.id) == endpointKey }),
                          endpoint.adjectiveSensitivity.rawValue <= context.maximumSensitivity.rawValue,
                          !context.exportableOnly || endpoint.exportability == .public_ else {
                        return unavailable("moot_review_tunnel")
                    }
                }
            }
            let storedTunnelID = storedTunnel?.id ?? request.tunnelID.uuidString
            let label = storedTunnel?.label ?? ""
            switch request.decision {
            case .endorse:
                let outcome = try await kit.endorseTunnel(in: handle, tunnelID: storedTunnelID, endorserID: reviewerID, tierLens: tierLens(for: label), now: context.now())
                return success(tool: "moot_review_tunnel", AriaV2MemoryMutationConfirmation.review(
                    arguments: reviewArguments,
                    server: .object([
                        "tunnel_id": .string(tunnelID), "new_endorser": .bool(outcome.newEndorser),
                        "distinct_endorsers": .integer(Int64(outcome.distinctEndorsers)), "contested": .bool(outcome.contested),
                    ])))
            case .reject where !isUserReviewer:
                // A MODEL rejection is an objection, not a verdict. It withdraws
                // only when no model endorsement stands; otherwise the tunnel
                // stays `.proposed` and is marked contested so the user sees a
                // disputed proposal rather than a silently buried one. Routing
                // this to respondToTunnel would give a machine the permanence of
                // a user rejection, whose pairs are never re-proposed.
                let outcome = try await kit.objectToTunnel(
                    in: handle, tunnelID: storedTunnelID, reviewerID: reviewerID,
                    tierLens: tierLens(for: label), now: context.now())
                return success(tool: "moot_review_tunnel", AriaV2MemoryMutationConfirmation.review(
                    arguments: reviewArguments,
                    server: .object([
                        "tunnel_id": .string(tunnelID), "withdrawn": .bool(outcome.withdrawn),
                        "contested": .bool(outcome.contested), "reviewer": .string("agent"),
                    ])))
            case .accept, .reject:
                // User verdicts only: `accept` is gated at the top of review, and a user
                // `reject` withdraws permanently — those pairs are never
                // re-proposed.
                try await kit.settleTunnel(
                    handle,
                    tunnelID: storedTunnelID,
                    accept: request.decision == .accept,
                    changedBy: reviewerID,
                    reason: request.note,
                    now: context.now())
                return success(tool: "moot_review_tunnel", AriaV2MemoryMutationConfirmation.review(
                    arguments: reviewArguments,
                    server: .object([
                        "tunnel_id": .string(tunnelID), "withdrawn": .bool(request.decision == .reject),
                        "contested": .bool(false), "reviewer": .string("user"),
                    ])))
            }
        } catch { return refusal("moot_review_tunnel", verb: "review", error: error) }
    }

    private func tunnelExportability(_ tunnel: Tunnel) -> AdjectiveExportability {
        AdjectiveExportability(rawValue: Int((tunnel.adjectiveBitmap >> 12) & 0x3F)) ?? .private_
    }

    private func tierLens(for label: String) -> ContradictionTier {
        if label.hasPrefix("dcp: ") { return .typedProven }
        if label.hasPrefix("tier2:") { return .lexicalStructural }
        return .lexicalValue
    }
}
