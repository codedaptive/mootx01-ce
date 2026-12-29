// PersistenceKitBackend+DecodeRow.swift
//
// The decode of a stored job row, refusing one whose columns do not hold their declared values.

import Foundation
// ─────────────────────────────────────────────────────────────────
// DO NOT REIMPLEMENT SUBSTRATE MATH.
//
// Substrate primitives (SimHash, Hamming, HLC, and the rest) live in
// SubstrateTypes, SubstrateKernel, and SubstrateML. The inventory is in
// docs/engineering/HARNESS_REFERENCE.md.
// ─────────────────────────────────────────────────────────────────
import SubstrateTypes
import PersistenceKit

extension PersistenceKitBackend {
    /// Why a stored job row was refused, carried as the `underlying` error of
    /// `QueueError.decodingFailed`: the column that does not hold its declared
    /// value. Names the column only, never the stored text.
    struct StoredJobUnreadable: Error, Sendable, Equatable {
        let column: String
    }

    /// Decode a stored job row, refusing with `QueueError.decodingFailed` any
    /// row whose columns do not hold their declared values, or whose
    /// `extensions` text does not parse as a JSON object (QUEUEKIT_SPEC I-6:
    /// extensions are never read as an empty map in its place). Internal so
    /// tests can call it.
    static func decodeRow(_ row: StorageRow) throws -> Job {
        guard case .text(let id) = row["id"] else {
            // `id` is the TEXT primary key: only a row written around the
            // backend reaches this (on SQLite a blob or NULL, since TEXT
            // affinity stores a number as text).
            throw QueueError.decodingFailed(
                jobID: JobID(rawValue: ""), underlying: StoredJobUnreadable(column: "id"))
        }
        let jobID = JobID(rawValue: id)
        func unreadable(_ column: String) -> QueueError {
            .decodingFailed(jobID: jobID, underlying: StoredJobUnreadable(column: column))
        }
        guard case .text(let stream) = row["stream_id"] else { throw unreadable("stream_id") }
        guard case .int(let phys) = row["physical_time"] else { throw unreadable("physical_time") }
        guard case .int(let logical) = row["logical_count"] else { throw unreadable("logical_count") }
        guard case .int(let node) = row["node_id"] else { throw unreadable("node_id") }
        guard case .int(let prio) = row["priority"] else { throw unreadable("priority") }
        guard case .blob(let payload) = row["payload"] else { throw unreadable("payload") }
        guard case .text(let extJSON) = row["extensions"] else { throw unreadable("extensions") }
        let exts: [String: CodableValue]
        do {
            exts = try WireFormat.decoder.decode([String: CodableValue].self, from: Data(extJSON.utf8))
        } catch {
            throw QueueError.decodingFailed(jobID: jobID, underlying: error)
        }
        let hlc = HLC(
            physicalTime: phys,
            logicalCount: Int32(truncatingIfNeeded: logical),
            nodeID: Int32(truncatingIfNeeded: node))
        return Job(
            id: JobID(rawValue: id),
            streamID: StreamID(rawValue: stream),
            submittedAt: hlc,
            priority: Int(prio),
            payload: payload,
            extensions: exts)
    }
}
