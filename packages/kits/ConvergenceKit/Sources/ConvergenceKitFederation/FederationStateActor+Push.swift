// FederationStateActor+Push.swift
//
// FederationStateActor's push: outbox read, fence check, sign and send.

import Foundation
import MootProductIdentity
import ConvergenceKit
import PersistenceKit
import SubstrateTypes
import os

private let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "ConvergenceKitFederation.Engine")

extension FederationStateActor {
    func push() async throws -> SyncReceipt {
        guard isEnabled, let manifest, let relay else { throw SyncError.notEnabled }
        if peers.isEmpty {
            return SyncReceipt.empty
        }
        guard let storage = self.storage else { throw SyncError.notEnabled }

        // readBatch does not delete; entries stay until confirm() after delivery.
        let outboxEntries = try await FedOutboxStore.readBatch(
            from: storage, table: Self.fedOutboxTable)

        var batch: [(entry: FedOutboxEntry, record: SyncRecord)] = []
        for entry in outboxEntries {
            let cached: SyncRecord
            do {
                cached = try SyncWireJSON.decode(SyncRecord.self, from: entry.payload)
            } catch {
                logger.warning("federation push: decode outbox payload failed for entry \(entry.id) — skipping")
                continue
            }
            // An authorizer error leaves the entry in the outbox for a later
            // push; it is neither sent nor retracted.
            do {
                let record = try await manifest.authorizeOutbound(cached)
                batch.append((entry: entry, record: record))
            } catch {
                logger.error("federation push: outbound authorizer failed for entry \(entry.id, privacy: .public); the entry stays queued: \(error, privacy: .public)")
            }
        }

        let pushedCount = try await sendFencedBatch(batch, relay: relay, storage: storage)

        let completedAt = Date()
        lastPushAt = completedAt
        let receipt = SyncReceipt(pushed: pushedCount, pulled: 0, conflicts: 0, timestamp: completedAt)
        emit(.pushCompleted(receipt: receipt))
        return receipt
    }

    /// Re-check at each handoff; a fence committed between peers changes the next
    /// envelope, but cannot recall a payload already accepted by an earlier peer.
    private func sendFencedBatch(
        _ authorized: [(entry: FedOutboxEntry, record: SyncRecord)],
        relay: any Relay,
        storage: any Storage
    ) async throws -> Int {
        guard !authorized.isEmpty else { return 0 }
        var batch = authorized
        // A refused mint throws before any fence purge or send; the outbox
        // is untouched.
        let batchHLC: PackedHLC
        do {
            batchHLC = PackedHLC(try hlcGenerator.send(now: nowMillis()))
        } catch HLCError.counterExhausted {
            throw SyncError.hlcCounterExhausted
        }
        var acceptedIDs = Set<UUID>()
        var anyPeerFailed = false
        for peer in peers {
            let fencedIDs = try await OutboundFenceStore.removeFencedEntries(
                batch.map { (id: $0.entry.id, tableName: $0.entry.tableName, rowKey: $0.entry.rowKey) },
                from: storage, sideTable: FederationSyncEngine.outboundFenceTable,
                outboxTable: Self.fedOutboxTable)
            batch.removeAll { fencedIDs.contains($0.entry.id) }
            guard !batch.isEmpty else { break }
            let envelope = try signedBatch(batch.map(\.record), hlc: batchHLC)
            do {
                try relay.send(to: peer.publicKey, message: envelope)
                // An earlier peer may have accepted an entry fenced before a later
                // handoff. Count accepted entry identities, not the latest batch size.
                acceptedIDs.formUnion(batch.map { $0.entry.id })
            } catch {
                logger.warning("federation push: relay send to peer \(peer.publicKey.base64EncodedString().prefix(8)) failed: \(error) — entries retained for retry")
                anyPeerFailed = true
            }
        }
        // Fence purges are independent of retry. Only surviving entries require
        // every actual send to succeed before they can be confirmed.
        if !anyPeerFailed {
            try await FedOutboxStore.confirm(
                ids: batch.map { $0.entry.id }, from: storage, table: Self.fedOutboxTable)
        }
        return acceptedIDs.count
    }

    /// Encode and sign precisely the survivors of this handoff's fresh fence read.
    private func signedBatch(_ records: [SyncRecord], hlc: PackedHLC) throws -> SignedEnvelope {
        let payload: Data
        do {
            payload = try JSONEncoder().encode(records)
        } catch {
            throw SyncError.encodingFailure(detail: "encode SyncRecords: \(error)")
        }
        let signature: Data
        do {
            signature = try localIdentity.sign(envelopeSigningBytes(
                senderPublicKey: localIdentity.publicKey, payloadKind: .syncRecordBatch,
                payload: payload, hlc: hlc))
        } catch {
            throw SyncError.encodingFailure(detail: "sign envelope: \(error)")
        }
        return SignedEnvelope(
            senderPublicKey: localIdentity.publicKey, payloadKind: .syncRecordBatch,
            payload: payload, signature: signature, hlc: hlc)
    }
}
