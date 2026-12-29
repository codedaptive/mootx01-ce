// DrawerStore+RespondToTunnel.swift
//
// `respondToTunnel`: the review of a proposed tunnel.

import Foundation
import CryptoKit
import MootProductIdentity
import OSLog
import IntellectusLib
import SubstrateKernel
import SubstrateLib
import SubstrateTypes
import PersistenceKit

extension DrawerStore {
    /// Review a `.proposed` tunnel: accept moves lifecycle (bits 3–5 of
    /// `operationalBitmap`) to `.active`; reject moves it to `.withdrawn`.
    ///
    /// Only tunnels currently in `.proposed` lifecycle are reviewable —
    /// reviewing an `.active`, `.superseded`, or `.withdrawn` tunnel throws
    /// `invalidContent` so a stale review request cannot silently rewrite a
    /// settled edge. A `.withdrawn` tunnel stays out of active reads
    /// permanently and its endpoint pair is the dedup memory that keeps the
    /// contradiction hunter from re-proposing a rejected pair.
    ///
    /// The transition records `changedBy` into the ext review ledger's
    /// `reviewedBy` field on EVERY transition, accept and reject alike. A
    /// malformed existing ext ledger throws (fail-loud) rather than being
    /// overwritten. `reason` is accepted for a stable verb signature; it is not persisted.
    ///
    /// - Parameters:
    ///   - tunnelId:  id of the proposed tunnel under review.
    ///   - accept:    true → `.active` (accepted); false → `.withdrawn` (rejected).
    ///   - changedBy: agent or user performing the review; recorded in
    ///     the ext ledger's `reviewedBy`.
    ///   - reason:    optional reviewer note; not persisted.
    ///   - now:       deterministic clock supplied by the caller.
    /// - Throws: `tunnelNotFound` if the tunnel does not exist;
    ///   `invalidContent` if it is not in `.proposed` lifecycle or its
    ///   ext ledger is corrupt.
    public func respondToTunnel(
        id tunnelId: String,
        accept: Bool,
        changedBy: String,
        reason: String? = nil,
        now: Date
    ) async throws {
        guard let existing = try await getTunnel(id: tunnelId) else {
            throw LocusKitError.tunnelNotFound(id: tunnelId)
        }
        guard existing.lifecycle == .proposed else {
            throw LocusKitError.invalidContent(
                "tunnel \(tunnelId) is \(existing.lifecycle) — only a proposed tunnel can be reviewed")
        }
        let reviewed = existing.withLifecycle(accept ? .active : .withdrawn)
        // Record who reviewed (ladder: reviewer identity on every
        // transition). Parse-tolerant of unknown ext tenants; fail-loud
        // on corruption.
        var ledger = try TunnelReviewLedger.parse(existing.ext)
        ledger.recordReview(by: changedBy)
        _ = try await storage.rowStore.update(
            table: "tunnels",
            values: [
                "operationalBitmap": .bitmap(reviewed.operationalBitmap),
                "ext": ledger.serialized().map { TypedValue.json(Data($0.utf8)) } ?? .null
            ],
            where: .eq(Column(table: "tunnels", name: "id"), .text(tunnelId))
        )
    }
}
