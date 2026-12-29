import Foundation
import LocusKit

extension JsonImportBridge {
    /// The fields that make a stored row "this seed record": `content`,
    /// `kind`, `eventTime` (to the millisecond), the wing and room it is
    /// filed under, and the `subject` when BOTH sides carry one. These are
    /// what the import writes from the record that define what the record
    /// says and where it lives. Not compared: sensitivity and
    /// exportability (the estate owner may reclassify a drawer without
    /// changing what it says), `captureDate` (it is the ingest clock, not
    /// content), and a stored subject when the seed has none (the backfill
    /// lane may have written one). The wing is compared only when the seed
    /// or the caller names one; otherwise the estate default wing applied at
    /// capture and any wing is accepted. Wing and room names compare the way
    /// the node tree matches them (`Node.normalizeLookupName`).
    ///
    /// - Returns: nil when `stored` is `record` as the seed says it, else the
    ///   name of the first differing field.
    static func firstMismatch(
        record: JsonSeedRecord,
        stored: Drawer,
        names: (wing: String, room: String)?,
        defaultWing: String?
    ) -> String? {
        // A withdrawn, erased or superseded row is not "the record is
        // present": skipping it would report a tombstoned record as imported.
        if stored.tombstonedAt != nil || !stored.isCurrentlyBelieved { return "row state (withdrawn or erased)" }
        if stored.content != record.content { return "content" }
        if stored.contentKind != record.kind { return "kind" }
        if millis(stored.eventTime) != millis(record.eventTime) { return "event time" }
        guard let names else { return "placement" }
        if let wing = record.wing ?? defaultWing,
           Node.normalizeLookupName(wing) != Node.normalizeLookupName(names.wing) { return "wing" }
        if Node.normalizeLookupName(record.room) != Node.normalizeLookupName(names.room) { return "room" }
        if let seedSubject = record.subject, let storedSubject = stored.subject,
           seedSubject != storedSubject { return "subject" }
        return nil
    }

    /// Epoch milliseconds, the precision the seed schema and the stored
    /// ISO8601 text both carry.
    private static func millis(_ date: Date) -> Int64 {
        Int64((date.timeIntervalSince1970 * 1000).rounded())
    }
}
