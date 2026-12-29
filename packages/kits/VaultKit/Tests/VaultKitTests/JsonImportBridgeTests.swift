import Testing
import Foundation
@testable import VaultKit

// JsonImportBridge tests: the fourth import lane (seed-file JSON schema v1).
//
// Parser and total pre-write validation: every schema rule has a failing input
// whose parse MUST throw a single error naming the FIRST offending element. The
// validator is pure and takes no estate handle, so it performs zero estate writes.
// The JsonImportPipeline, JsonImportWrite and JsonImportReceipt suites cover
// collision, frame build, windowed write, relationships, and receipt.
@Suite("JsonImportBridge seed-file schema v1")
struct JsonImportBridgeTests: JsonImportSuite {

    // MARK: - Valid seed

    @Test("valid fixture seed parses with defaults applied and file order kept")
    func validFixtureParses() throws {
        let data = try Data(contentsOf: Self.fixtureSeedURL)
        let file = try JsonSeedFile.parse(data: data, limits: .default, now: Date(timeIntervalSince1970: 1_790_000_000))

        #expect(file.formatVersion == 1)
        #expect(file.name == "fixture-valid-seed")
        #expect(file.records.count == 3)
        #expect(file.facts.count == 2)
        #expect(file.tunnels.count == 2)

        // records array order IS ingestion order — never sorted.
        #expect(file.records.map(\.id) == ["r0001", "r0002", "r0003"])

        // Optional fields get schema-v1 defaults.
        let r2 = file.records[1]
        #expect(r2.wing == nil)
        #expect(r2.kind == .prose)
        #expect(r2.sensitivity == .normal)
        #expect(r2.exportability == .private_)

        // Explicit fields survive verbatim.
        let r3 = file.records[2]
        #expect(r3.wing == "Benchmark")
        #expect(r3.kind == .transcript)
        #expect(r3.sensitivity == .elevated)
        #expect(r3.exportability == .public_)

        // Tunnel kinds decode from the closed vocabulary.
        #expect(file.tunnels[0].kind == .supersedes)
        #expect(file.tunnels[1].kind == .references)
        #expect(file.tunnels[1].label == nil)
    }

    @Test("fractional-second UTC event_time parses to the exact instant")
    func fractionalSecondsParse() throws {
        let file = try parse(seed(records: """
            [{"id": "r1", "content": "c", "event_time": "2026-01-05T08:15:00.250Z", "room": "rm"}]
            """))
        let expected = ISO8601DateFormatter().date(from: "2026-01-05T08:15:00Z")!
            .addingTimeInterval(0.25)
        #expect(abs(file.records[0].eventTime.timeIntervalSince(expected)) < 0.001)
    }

    // MARK: - Malformed document

    @Test("malformed JSON is one hard error")
    func malformedJSON() {
        expectParseError("{not json", contains: ["malformed JSON"])
    }

    @Test("a JSON array at top level is rejected — the seed is an object")
    func topLevelArrayRejected() {
        expectParseError("[1, 2]", contains: ["top level", "object"])
    }

    @Test("wrong format_version is a hard error naming the version found")
    func wrongFormatVersion() {
        expectParseError(
            #"{"format_version": 2, "name": "t", "records": []}"#,
            contains: ["format_version", "2", "expected 1"])
    }

    @Test("missing format_version is a hard error")
    func missingFormatVersion() {
        expectParseError(
            #"{"name": "t", "records": []}"#,
            contains: ["format_version", "missing"])
    }

    @Test("missing or empty name is a hard error")
    func missingName() {
        expectParseError(
            #"{"format_version": 1, "records": []}"#,
            contains: ["name", "missing or empty"])
        expectParseError(
            #"{"format_version": 1, "name": "", "records": []}"#,
            contains: ["name", "missing or empty"])
    }

    @Test("missing records array is a hard error")
    func missingRecords() {
        expectParseError(
            #"{"format_version": 1, "name": "t"}"#,
            contains: ["records", "missing"])
    }

    @Test("unknown top-level key is rejected (rigid schema)")
    func unknownTopLevelKey() {
        expectParseError(
            #"{"format_version": 1, "name": "t", "records": [], "extra": 1}"#,
            contains: ["unknown top-level key", "extra"])
    }

    // MARK: - Record rules

    @Test("record missing id is a hard error naming the index")
    func recordMissingID() {
        expectParseError(
            seed(records: #"[{"content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm"}]"#),
            contains: ["record[0]", "id", "missing or empty"])
    }

    @Test("duplicate record id is a hard error naming the id")
    func duplicateRecordID() {
        expectParseError(
            seed(records: """
                [{"id": "r1", "content": "a", "event_time": "2026-01-01T00:00:00Z", "room": "rm"},
                 {"id": "r2", "content": "b", "event_time": "2026-01-01T00:00:00Z", "room": "rm"},
                 {"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm"}]
                """),
            contains: ["record[2]", "\"r1\"", "duplicate id"])
    }

    @Test("empty content is a hard error naming the record (I-5)")
    func emptyContent() {
        expectParseError(
            seed(records: #"[{"id": "r1", "content": "", "event_time": "2026-01-01T00:00:00Z", "room": "rm"}]"#),
            contains: ["record[0]", "\"r1\"", "content", "empty"])
    }

    @Test("missing event_time is a hard error naming the record")
    func missingEventTime() {
        expectParseError(
            seed(records: #"[{"id": "r1", "content": "c", "room": "rm"}]"#),
            contains: ["record[0]", "\"r1\"", "event_time", "missing"])
    }

    @Test("non-UTC or garbage event_time is a hard error naming the value")
    func badEventTime() {
        // Garbage.
        expectParseError(
            seed(records: #"[{"id": "r1", "content": "c", "event_time": "yesterday", "room": "rm"}]"#),
            contains: ["record[0]", "event_time", "yesterday"])
        // Offset form is rejected — schema v1 pins UTC "Z".
        expectParseError(
            seed(records: #"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00+02:00", "room": "rm"}]"#),
            contains: ["record[0]", "event_time", "+02:00"])
        // Fraction width other than 3 digits is rejected (pinned shape).
        expectParseError(
            seed(records: #"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00.25Z", "room": "rm"}]"#),
            contains: ["record[0]", "event_time", "0.25Z"])
        // Calendar-invalid date is rejected.
        expectParseError(
            seed(records: #"[{"id": "r1", "content": "c", "event_time": "2026-02-30T00:00:00Z", "room": "rm"}]"#),
            contains: ["record[0]", "event_time", "2026-02-30"])
    }

    @Test("Unicode (non-ASCII) digits in event_time are rejected — no crash (VK-01 Finding 5)")
    func eventTimeUnicodeDigitsRejected() {
        // Fullwidth digit '２' (U+FF12) passes Character.isNumber but is not
        // an ASCII digit. The ASCII-only check rejects it before any integer parse.
        // "２026" — fullwidth 2 in the year position.
        let fullwidthYear = "２026-01-01T00:00:00Z"
        expectParseError(
            seed(records: #"[{"id":"r1","content":"c","event_time":"\#(fullwidthYear)","room":"rm"}]"#),
            contains: ["record[0]", "event_time"])
        // Arabic-Indic digit '١' (U+0661) in the month position.
        let arabicMonth = "2026-١1-01T00:00:00Z"
        expectParseError(
            seed(records: #"[{"id":"r2","content":"c","event_time":"\#(arabicMonth)","room":"rm"}]"#),
            contains: ["record[0]", "event_time"])
    }

    @Test("missing or empty room is a hard error naming the record")
    func missingRoom() {
        expectParseError(
            seed(records: #"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z"}]"#),
            contains: ["record[0]", "\"r1\"", "room", "missing or empty"])
    }

    @Test("empty wing is a hard error (omit the key to use the default wing)")
    func emptyWing() {
        expectParseError(
            seed(records: #"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm", "wing": ""}]"#),
            contains: ["record[0]", "wing", "empty"])
    }

    @Test("unknown record kind / sensitivity / exportability are hard errors")
    func badEnumLabels() {
        expectParseError(
            seed(records: #"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm", "kind": "poem"}]"#),
            contains: ["record[0]", "kind", "poem"])
        expectParseError(
            seed(records: #"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm", "sensitivity": "hush"}]"#),
            contains: ["record[0]", "sensitivity", "hush"])
        expectParseError(
            seed(records: #"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm", "exportability": "shared"}]"#),
            contains: ["record[0]", "exportability", "shared"])
    }

    @Test("secret + public is rejected in total validation (I-22)")
    func secretPublicRejected() {
        // The storage gate refuses secret+public on every write; the
        // validator must reject it BEFORE any window commits, or a
        // multi-window seed could land partially.
        expectParseError(
            seed(records: #"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm", "sensitivity": "secret", "exportability": "public"}]"#),
            contains: ["record[0]", "\"r1\"", "public", "secret", "I-22"])
        // secret + private (default) remains valid.
        #expect(throws: Never.self) {
            _ = try parse(seed(records: #"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm", "sensitivity": "secret"}]"#))
        }
    }

    @Test("unknown record key is rejected (rigid schema)")
    func unknownRecordKey() {
        expectParseError(
            seed(records: #"[{"id": "r1", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm", "mood": "hopeful"}]"#),
            contains: ["record[0]", "unknown key", "mood"])
    }

    // MARK: - Fact rules

    @Test("fact with empty subject/predicate/object is a hard error")
    func emptyFactField() {
        expectParseError(
            seed(facts: #"[{"subject": "", "predicate": "p", "object": "o", "record_id": "r1"}]"#),
            contains: ["fact[0]", "subject", "empty"])
    }

    @Test("dangling fact record_id is a hard error naming the id")
    func danglingFactRecordID() {
        expectParseError(
            seed(facts: #"[{"subject": "s", "predicate": "p", "object": "o", "record_id": "r9999"}]"#),
            contains: ["fact[0]", "record_id", "\"r9999\"", "does not resolve"])
    }

    // MARK: - Tunnel rules

    @Test("dangling tunnel endpoints are hard errors naming the id")
    func danglingTunnelEndpoints() {
        expectParseError(
            seed(tunnels: #"[{"from": "r9", "to": "r1", "kind": "references"}]"#),
            contains: ["tunnel[0]", "from", "\"r9\"", "does not resolve"])
        expectParseError(
            seed(tunnels: #"[{"from": "r1", "to": "r8", "kind": "references"}]"#),
            contains: ["tunnel[0]", "to", "\"r8\"", "does not resolve"])
    }

    @Test("unknown tunnel kind is a hard error listing the closed vocabulary")
    func badTunnelKind() {
        expectParseError(
            seed(tunnels: #"[{"from": "r1", "to": "r1", "kind": "links"}]"#),
            contains: ["tunnel[0]", "kind", "links", "references"])
    }

    // MARK: - Budget ceilings

    @Test("row ceiling: records+facts+tunnels beyond the limit is a hard error")
    func rowCeiling() {
        var limits = JsonImportLimits.default
        limits.maxRows = 2
        expectParseError(
            seed(records: """
                [{"id": "r1", "content": "a", "event_time": "2026-01-01T00:00:00Z", "room": "rm"},
                 {"id": "r2", "content": "b", "event_time": "2026-01-01T00:00:00Z", "room": "rm"},
                 {"id": "r3", "content": "c", "event_time": "2026-01-01T00:00:00Z", "room": "rm"}]
                """),
            limits: limits,
            contains: ["row ceiling", "3", "2"])
    }

    @Test("byte ceiling: an oversized document is a hard error before decode")
    func byteCeiling() {
        var limits = JsonImportLimits.default
        limits.maxSeedFileBytes = 16
        expectParseError(seed(), limits: limits, contains: ["byte ceiling", "16"])
    }
}
