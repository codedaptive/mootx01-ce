// PendingSkewQueue.swift
//
// Durable queue for SyncRecords whose schemaVersion exceeds the local
// manifest's schemaVersion at pull time.
//
// PROBLEM: when a sender is on a newer schema version than the receiver,
// the pull path encounters a schemaVersion mismatch. Without a hold, the
// record would count as a conflict and the change token would advance past
// it. The record would then be lost, even after the receiving app updated
// its schema, and sync would stall silently between app versions.
//
// SOLUTION: hold future-schema records in this queue. At enable() time,
// records whose schema_version matches the newly-enabled manifest version
// are replayed through the normal applyInbound path (echo suppressor
// active by construction). Records with an even higher version remain in
// the queue for the next schema migration.
//
// Table schema (both _ck_pending_skew and _fed_pending_skew):
//   id             UUID — primary key derived from the table, row key and full HLC.
//   table_name     TEXT — application table the record belongs to.
//   row_key        TEXT — UUID as TEXT (primary key of the application row).
//   schema_version INT  — schemaVersion from the wire record (sender's version).
//   received_at    TEXT — ISO8601 of the caller's now (oldest-eviction ordering).
//                         Date storage is TEXT per schema invariants.
//   payload        BLOB — JSON-encoded SyncRecord (full wire format; round-trips
//                         through SyncWireJSON.decode(SyncRecord.self, from:)).
//
// Payload encoding: SyncRecord is the shared wire format for both backends.
// CloudKit converts DecodedRecord → SyncRecord before enqueueing (conversion
// in DecodedRecord+AsSyncRecord.swift). Federation enqueues the original SyncRecord directly.
//
// Cap rule (Playground Rule 8 — bounded-queue relief valve):
// When the held count exceeds `cap` (512), oldest entries by received_at
// then id ascending are evicted and the caller is expected to log a warning.
// This bounds storage growth when a device is offline across many schema migrations.
// An evicted record is dropped from this device, and nothing re-requests it.
// The row is refreshed only when the sender writes it again, and that write
// carries the schema version the sender is on at push time.

import Foundation
import PersistenceKit
import SubstrateTypes

/// Durable queue operations for schema-skew pending records.
///
/// Both CloudKit and Federation backends share this module via the
/// `ConvergenceKit` target. The table name is a parameter so the same
/// functions serve `_ck_pending_skew` and `_fed_pending_skew`.
///
/// All write operations use the sync-tagged storage variants
/// (upsertSync / deleteSync) so the storage observer does not capture
/// side-table writes as outbound changes (I-10 echo suppression).
public enum PendingSkewQueue {

    /// Maximum held entries before oldest-eviction fires.
    ///
    /// 512 bounds the queue against unbounded growth during extended offline
    /// periods spanning multiple schema versions. When exceeded, the oldest
    /// entries by received_at, then id ascending, are evicted. An evicted record
    /// is not re-requested: the row is refreshed only when the sender writes it again.
    /// (Playground Rule 8 — bounded-queue relief valve.)
    public static let cap = 512

    /// Derive a stable version-8 UUID from the record's table, row key and full HLC.
    ///
    /// FNV-1a-128 hashes UTF-8(table), a zero delimiter, the RFC 4122 row-key bytes
    /// and the 16 little-endian HLC wire bytes. The hash becomes big-endian UUID
    /// bytes with version 8 and the RFC variant, identically in Swift and Rust.
    /// Re-delivery of the same record therefore addresses the same held entry.
    public static func entryID(for record: SyncRecord) -> UUID {
        var input = Array(record.table.utf8)
        input.append(0)
        withUnsafeBytes(of: record.rowKey.uuid) { input.append(contentsOf: $0) }
        input.append(contentsOf: record.hlc.asHLC.wireBytes)

        // The FNV-1a-128 offset basis and prime; multiplication wraps modulo 2^128.
        var hash: UInt128 = 0x6c62272e07bb014262b821756295c58d
        let prime: UInt128 = 0x0000000001000000000000000000013B
        for byte in input {
            hash ^= UInt128(byte)
            hash = hash &* prime
        }
        var bytes = (0..<16).map { UInt8(truncatingIfNeeded: hash >> ((15 - $0) * 8)) }
        // Custom version 8 and RFC variant leave the other hash bits intact.
        bytes[6] = (bytes[6] & 0x0F) | 0x80
        bytes[8] = (bytes[8] & 0x3F) | 0x80
        return UUID(uuid: (
            bytes[0], bytes[1], bytes[2], bytes[3],
            bytes[4], bytes[5], bytes[6], bytes[7],
            bytes[8], bytes[9], bytes[10], bytes[11],
            bytes[12], bytes[13], bytes[14], bytes[15]
        ))
    }
}
