// FederationStateActor+Pull.swift
//
// FederationStateActor's pull: drain, verify and apply inbound envelopes.
// Over 150 lines: pull is one method of about 155 lines, and splitting a
// method body is a logic change, not a file split.

import Foundation
import MootProductIdentity
import ConvergenceKit
import SubstrateTypes
import os

private let logger = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "ConvergenceKitFederation.Engine")

extension FederationStateActor {
    func pull() async throws -> SyncReceipt {
        // One cycle instant stamps held records, the receipt, lastPullAt and GC.
        let now = Date()
        guard isEnabled, let manifest, let storage, let relay else { throw SyncError.notEnabled }
        // Captured with `storage`: the enable this pull's applies belong to.
        let generation = cloudKitOutboxGeneration
        var appliedCount = 0
        var conflicts = 0
        var fedSkewHeldCount = 0
        // Row keys per table for the post-apply integrity hook.
        var appliedByTable: [String: [UUID]] = [:]
        var deletedByTable: [String: [UUID]] = [:]

        // One inbox for every peer, keyed by this engine's key; the sender is
        // resolved through the pairing registry.
        let envelopes = relay.drain(for: localIdentity.publicKey)
        for envelope in envelopes {
                // The pairing kinds never travel the relay; skip, not a conflict.
                if envelope.payloadKind == .pairingProposal
                    || envelope.payloadKind == .pairingAcceptance {
                    continue
                }

                // Trust comes from the pairing registry, not the envelope: an
                // unregistered sender key is a conflict.
                guard let peer = peers.first(where: {
                    $0.publicKey == envelope.senderPublicKey
                }) else {
                    conflicts += 1
                    logger.error("federation-auth: senderPublicKey \(envelope.senderPublicKey.base64EncodedString()) not in pairing registry — rejected")
                    continue
                }

                // Equal by the lookup above; kept explicit so a change to the
                // lookup fails closed instead of passing silently.
                guard envelope.senderPublicKey == peer.publicKey else {
                    conflicts += 1
                    logger.error("federation-auth: senderPublicKey \(envelope.senderPublicKey.base64EncodedString()) does not match registered peer key \(peer.publicKey.base64EncodedString()) — rejected")
                    continue
                }

                guard envelope.payloadKind == .syncRecordBatch else {
                    conflicts += 1
                    logger.error("unknown payload kind \(envelope.payloadKind.rawValue) from \(envelope.senderPublicKey.base64EncodedString())")
                    continue
                }

                // Verify over the canonical bytes, with the registered peer key
                // as both the sender field and the verifying key.
                let signingBytes = envelopeSigningBytes(
                    senderPublicKey: peer.publicKey,          // registered key, not envelope claim
                    payloadKind: envelope.payloadKind,
                    payload: envelope.payload,
                    hlc: envelope.hlc
                )
                guard FederationSignature.verify(
                    envelope.signature,
                    of: signingBytes,
                    by: peer.publicKey                        // registered key, not envelope claim
                ) else {
                    conflicts += 1
                    logger.error("federation-auth: signature verification failed for registered peer \(peer.publicKey.base64EncodedString())")
                    continue
                }

                let records: [SyncRecord]
                do {
                    records = try SyncWireJSON.decode([SyncRecord].self, from: envelope.payload)
                } catch {
                    conflicts += 1
                    continue
                }

                for record in records {
                    // The reason the refusal line names if this record is
                    // refused; each step sets it before it can throw.
                    var refusal = "kit mismatch"
                    do {
                        guard record.kitID == manifest.kitID else {
                            throw SyncError.kitMismatch(expected: manifest.kitID, received: record.kitID)
                        }
                        // Newer schema: hold in _fed_pending_skew (not a
                        // conflict); enable() replays it after an upgrade.
                        // Older schema: refuse, because missing fields would
                        // overwrite newer columns with defaults.
                        if record.schemaVersion > manifest.schemaVersion {
                            refusal = "schema-skew hold failed"
                            try await PendingSkewQueue.enqueue(
                                record,
                                to: storage,
                                sideTable: Self.fedPendingSkewTable,
                                now: now
                            )
                            fedSkewHeldCount += 1
                            continue
                        } else if record.schemaVersion < manifest.schemaVersion {
                            refusal = "older schema"
                            throw SyncError.schemaMismatch(
                                expected: manifest.schemaVersion,
                                received: record.schemaVersion
                            )
                        }
                        refusal = "unknown table"
                        guard let syncedTable = manifest.table(named: record.table) else {
                            throw SyncError.unsupportedTable(name: record.table)
                        }
                        guard syncedTable.direction != .pushOnly else { continue }

                        refusal = "apply refused"
                        try await applyInbound(record, syncedTable: syncedTable, storage: storage,
                                               cloudKitOutboxGeneration: generation)
                        appliedCount += 1
                        if record.event == .delete {
                            deletedByTable[record.table, default: []].append(record.rowKey)
                        } else {
                            appliedByTable[record.table, default: []].append(record.rowKey)
                        }
                    } catch {
                        // One line per refused record, table and key only: the
                        // error's text can carry the peer's values.
                        InboundRefusalLog.write(
                            table: InboundRefusalLog.tableLabel(record.table,
                                                                declared: manifest.table(named: record.table) != nil),
                            key: record.rowKey.uuidString.lowercased(), reason: refusal, to: logger)
                        conflicts += 1
                    }
                }
            }

        if fedSkewHeldCount > 0 {
            emit(.recordsHeldForMigration(count: fedSkewHeldCount))
        }

        lastPullAt = now

        // Post-apply integrity hook, once per batch with applies. A hook throw
        // counts as one conflict and never aborts the cycle. Hook writes are
        // `.local` and ship through the outbox.
        if appliedCount > 0 {
            let batch = AppliedBatch(
                storage: storage,
                appliedByTable: appliedByTable,
                deletedByTable: deletedByTable
            )
            conflicts += await invokeIntegrityHook(manifest.postApplyIntegrityHook, batch: batch)
        }

        let receipt = SyncReceipt(pushed: 0, pulled: appliedCount, conflicts: conflicts, timestamp: now)
        if appliedCount > 0 {
            emit(.remoteChangesApplied(count: appliedCount))
        }
        // Daily tombstone GC of `_fed_sync_meta`; a failure never fails the pull.
        try? await gcIfDue(nowMs: EpochMillis.from(now))
        return receipt
    }
}
