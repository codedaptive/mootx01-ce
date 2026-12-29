import Foundation
import LocusKit

/// A fully validated seed file. Constructing one via `parse(data:limits:now:)`
/// IS phases 1–2 of the import: after it returns, every schema rule holds
/// and the import may proceed to estate work knowing the file cannot fail
/// validation mid-write.
public struct JsonSeedFile: Sendable, Equatable {

    /// The only version this parser accepts.
    public static let supportedFormatVersion = 1

    public var formatVersion: Int
    /// Non-empty seed name (carried into the receipt for traceability).
    public var name: String
    /// Records in FILE ORDER — the validator never reorders them.
    public var records: [JsonSeedRecord]
    public var facts: [JsonSeedFact]
    public var tunnels: [JsonSeedTunnel]

    // Closed key vocabularies (rigid schema: unknown keys are hard errors,
    // because a misspelled optional key silently changing an estate is
    // exactly the partial-damage class this lane exists to eliminate).
    private static let topLevelKeys: Set<String> =
        ["format_version", "name", "records", "facts", "tunnels"]
    static let recordKeys: Set<String> =
        ["id", "content", "event_time", "wing", "room", "kind",
         "sensitivity", "exportability", "subject", "capture_date"]

    /// Record kinds admitted at this boundary — the same six content kinds
    /// the `moot_file_memory` surface accepts. The internal kinds
    /// (`fingerprintOnly`, `dataset`) are deliberately NOT importable: they
    /// are system-managed representations, not seedable content.
    static let kindLabels: [String: ContentKind] = [
        "prose": .prose, "code": .code, "transcript": .transcript,
        "list": .list, "structuredJSON": .structuredJSON,
        "imageCaption": .imageCaption,
    ]

    // MARK: Parse + total validation (phases 1–2)

    /// Parse and validate a whole seed file BEFORE any estate work.
    ///
    /// Any violation throws `VaultKitError.seedFileInvalid` with ONE message
    /// naming the first offending element (record index + id where
    /// applicable). Messages are pinned byte-identical across ports.
    /// `now` is the import instant supplied by the caller (deterministic
    /// clock discipline) — it anchors the capture_date future-skew gate.
    public static func parse(data: Data, limits: JsonImportLimits, now: Date) throws -> JsonSeedFile {
        // Byte ceiling on the in-memory document. `importSeed` additionally
        // charges the on-disk size before reading (palace pattern); this
        // check keeps the parser safe for callers that hand it raw bytes.
        guard data.count <= limits.maxSeedFileBytes else {
            throw err("seed file exceeds byte ceiling: \(data.count) bytes > limit \(limits.maxSeedFileBytes)")
        }

        // Phase 1 — parse. Library error detail is deliberately omitted: parsers
        // phrase failures differently, and error output must match across ports.
        guard let parsed = try? JSONSerialization.jsonObject(with: data) else {
            throw err("seed file is malformed JSON")
        }
        guard let root = parsed as? [String: Any] else {
            throw err("seed file top level must be a JSON object")
        }

        // Rigid schema: unknown top-level keys are hard errors. Sorted so
        // the "first" offender is deterministic across map orderings.
        if let unknown = root.keys.filter({ !topLevelKeys.contains($0) }).sorted().first {
            throw err("unknown top-level key \"\(unknown)\" — schema v1 keys are format_version, name, records, facts, tunnels")
        }

        // format_version gate runs FIRST among field checks: a future-version
        // file must fail on the version, not on whatever field changed.
        guard let versionValue = root["format_version"] else {
            throw err("format_version is missing (expected 1)")
        }
        guard let version = intValue(versionValue) else {
            throw err("format_version must be an integer (expected 1)")
        }
        guard version == supportedFormatVersion else {
            throw err("unsupported format_version: found \(version), expected 1")
        }

        guard let name = root["name"] as? String, !name.isEmpty else {
            throw err("name is missing or empty")
        }

        guard let recordsRaw = root["records"] as? [Any] else {
            throw err("records is missing (expected an array)")
        }
        let factsRaw = try optionalArray(root, "facts")
        let tunnelsRaw = try optionalArray(root, "tunnels")

        // Row ceiling — ONE total across all three sections.
        let totalRows = recordsRaw.count + factsRaw.count + tunnelsRaw.count
        guard totalRows <= limits.maxRows else {
            throw err("seed file exceeds row ceiling: \(totalRows) elements > limit \(limits.maxRows)")
        }

        // Phase 2 — total validation, in file order, first offender wins.
        var records: [JsonSeedRecord] = []
        records.reserveCapacity(recordsRaw.count)
        var seenIDs: Set<String> = []
        for (index, element) in recordsRaw.enumerated() {
            let record = try parseRecord(element, index: index, seenIDs: &seenIDs, now: now)
            records.append(record)
        }
        let recordIDs = seenIDs

        var facts: [JsonSeedFact] = []
        facts.reserveCapacity(factsRaw.count)
        for (index, element) in factsRaw.enumerated() {
            facts.append(try parseFact(element, index: index, recordIDs: recordIDs))
        }

        var tunnels: [JsonSeedTunnel] = []
        tunnels.reserveCapacity(tunnelsRaw.count)
        for (index, element) in tunnelsRaw.enumerated() {
            tunnels.append(try parseTunnel(element, index: index, recordIDs: recordIDs))
        }

        return JsonSeedFile(
            formatVersion: version, name: name,
            records: records, facts: facts, tunnels: tunnels)
    }
}
