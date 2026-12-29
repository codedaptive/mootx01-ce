// ISO8601.swift
//
// The canonical timestamp text codec and millisecond rule for the durable
// backends (PERSISTENCEKIT_SPEC I-3). SQLite writes the text; PostgreSQL binds
// the same clamped millisecond as a native TIMESTAMPTZ. InMemory keeps the
// written value unchanged. LocusKit reads and writes its manifest dates here,
// and GeniusLocusKit stamps its preference-table `updated_at` here.

import Foundation
import MootProductIdentity
import OSLog

let iso8601Log = Logger(subsystem: MootProductIdentity.Logging.subsystem, category: "PersistenceKit.ISO8601")

// ─────────────────────────────────────────────────────────────────
// Write-boundary clamp constants, in milliseconds.
//
// RFC 3339 text has four-digit years. Readers (`date(from:)` here and
// the Rust parser) read any of them, 0000 included, but the writer keeps to
// 0001-9999, the range both ports agree to store. An extreme Date (a
// millisecond epoch accidentally treated as seconds, a bad Vault frontmatter
// `created` field) would otherwise print as "+59009-..." and never read
// back. The writer clamps to the readable range instead. The clamped value
// is wrong but readable; the warning log is the signal to fix the upstream.
//
// Milliseconds since 1970-01-01T00:00:00Z:
//   ISO8601.minRoundTripMilliseconds = 0001-01-01T00:00:00.000Z (-62135596800000)
//   ISO8601.maxRoundTripMilliseconds = 9999-12-31T23:59:59.999Z (+253402300799999)
// The ceiling keeps the last millisecond of 9999. The same
// range is the one a PostgreSQL TIMESTAMPTZ read accepts (I-3).
// ─────────────────────────────────────────────────────────────────

/// The canonical timestamp codec for PersistenceKit's durable backends,
/// SQLite and PostgreSQL (PERSISTENCEKIT_SPEC I-3): the clamped epoch
/// millisecond, its `YYYY-MM-DDTHH:MM:SS.fffZ` and whole-second
/// `YYYY-MM-DDTHH:MM:SSZ` text forms, and their reader. InMemory keeps the
/// written value unchanged. Kits with timestamp text columns of their own
/// (LocusKit's manifest, GeniusLocusKit's preference-table `updated_at`
/// stamps) use this codec too.
public enum ISO8601 {
    /// 0001-01-01T00:00:00.000Z in epoch milliseconds: the floor of the write
    /// clamp, and the lowest millisecond a PostgreSQL TIMESTAMPTZ read accepts
    /// (PERSISTENCEKIT_SPEC I-3).
    public static let minRoundTripMilliseconds: Int64 = -62_135_596_800_000

    /// 9999-12-31T23:59:59.999Z in epoch milliseconds: the ceiling of the
    /// write clamp, which keeps the last millisecond of 9999, and the highest
    /// millisecond a PostgreSQL TIMESTAMPTZ read accepts (PERSISTENCEKIT_SPEC
    /// I-3).
    public static let maxRoundTripMilliseconds: Int64 = 253_402_300_799_999
}
