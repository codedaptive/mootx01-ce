import Foundation
import LocusKit

// MARK: - Schema types (seed-file schema v1)

/// One validated record from the seed file's `records` array.
public struct JsonSeedRecord: Sendable, Equatable {
    /// File-unique stable id; the lineage anchor
    /// (`DrawerMapping.lineageID(forStableSourceKey:)` over this string).
    public var id: String
    /// Non-empty drawer content (I-5).
    public var content: String
    /// Event time — schema v1 pins UTC ISO8601 with a trailing "Z"
    /// (offset forms are rejected for cross-port parser parity).
    public var eventTime: Date
    /// Optional wing; nil files under the import's default wing.
    public var wing: String?
    /// Non-empty room path.
    public var room: String
    /// Content kind; schema default `prose`.
    public var kind: ContentKind
    /// Sensitivity adjective; schema default `normal`.
    public var sensitivity: AdjectiveSensitivity
    /// Exportability adjective; schema default `private`.
    public var exportability: AdjectiveExportability
    /// Optional subject line (schema v1.1). When present: non-empty,
    /// ≤ `DrawerStore.subjectLengthContract` (120) chars. Written via
    /// `setSubjectRepresentation(import-v1)` after captureBatch. Absent
    /// → the drawer enters the estate's subject-debt queue for AI
    /// backfill.
    public var subject: String?
    /// Per-record capture timestamp (schema v1.2). When present, the
    /// record's capture path uses this as the ingest clock (`filedAt`)
    /// instead of the batch `now`. Capture HLC physical time derives
    /// from this value, enabling spread-capture benchmarks where
    /// different records simulate being filed at distinct instants.
    /// Absent → the batch `now` is used.
    public var captureDate: Date?
}
