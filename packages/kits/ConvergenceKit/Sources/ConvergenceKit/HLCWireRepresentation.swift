/// Wire representation used for HLC fields (row-level `moot_sync_hlc`,
/// tombstone HLC, and `TypedValue.hlc` columns) when encoding or decoding
/// CKRecord data in a zone managed by `CKRecordMapping`.
///
/// This is a **local CloudKit encoding directive** — it lives in the manifest
/// and is never transmitted on the wire inside a CKRecord. The canonical
/// HLC wire format for federation and JSON (`PackedHLC` / `SyncValueBox.hlc`)
/// is always full-width and is unaffected by this declaration.
///
/// WHY a dedicated declaration rather than inferring from `schemaVersion`:
/// Existing callers already use schemaVersion 2 and 3 with the default
/// representation. Tying the representation to schemaVersion would silently
/// change their encoding, so the opt-in must be explicit per zone.
public enum HLCWireRepresentation: String, Sendable {
    /// Default. Row-level `moot_sync_hlc`, tombstone HLC, and
    /// `TypedValue.hlc` columns are encoded as a packed `Int64` via
    /// `NSNumber`. Layout: 48-bit `physicalTime` | 12-bit `logicalCount`
    /// | 4-bit `nodeID`. Byte-identical to all existing zones.
    ///
    /// Limitation: `logicalCount` values above 4095 (12-bit cap) and
    /// `physicalTime` bits above 47 are silently truncated. Zones that need
    /// lossless HLCs use `.fullWidthV2`.
    case legacyPacked

    /// Explicit opt-in for Fulcrum's v2 zone. Row-level `moot_sync_hlc`,
    /// tombstone HLC, and `TypedValue.hlc` columns are encoded as
    /// `Data(HLC.wireBytes)` — exactly 16 bytes (8 bytes `physicalTime`
    /// LE + 4 bytes `logicalCount` LE + 4 bytes `nodeID` LE). Fully
    /// lossless: no component is truncated regardless of magnitude.
    ///
    /// Strict decode: `CKRecordMapping.decode(_:representation:)` fails
    /// closed (`SyncError.decodingFailure`) on any deviation — packed
    /// `NSNumber` where `Data` is expected, wrong-length `Data`, malformed
    /// wire bytes, or a column HLC in one representation while the
    /// row-level HLC is in the other (mixed-representation record).
    case fullWidthV2
}
