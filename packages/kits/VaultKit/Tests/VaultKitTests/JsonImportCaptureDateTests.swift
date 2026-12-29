import Testing
import Foundation
import LocusKit
import GeniusLocusKit
@testable import VaultKit

// Over 150 lines: one suite for the capture_date field: parser tests first, then pipeline tests that import a seed file.

// Schema v1.2: optional per-record capture_date field.
//
// Each import record may carry an optional "capture_date" (UTC ISO8601
// instant). When present, that record's capture path receives it as the
// ingest clock: the resulting drawer's `filedAt` equals the per-record
// date, and the capture HLC physical time derives from it. Records
// without "capture_date" keep the batch `now`. Validates strictly: a malformed
// value is an error naming the record index and id.
@Suite("JsonImportBridge schema v1.2 — capture_date field")
struct JsonImportCaptureDateTests: JsonImportSeedFileSuite {

    static let estateOwner = "jsonimport-capturedate-tests"
    static let seedFilePrefix = "jsonimport-cd-"

    // MARK: — Parser tests (pure, no estate)

    @Test("capture_date present and valid populates captureDate on JsonSeedRecord")
    func captureDateParsed() throws {
        let file = try parse("""
        {"format_version":1,"name":"t","records":[
          {"id":"cd1","content":"c","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "capture_date":"2026-01-15T10:00:00Z"}
        ]}
        """)
        let fmt = ISO8601DateFormatter()
        let expected = fmt.date(from: "2026-01-15T10:00:00Z")
        let parsed = try #require(file.records[0].captureDate,
                                  "captureDate must be non-nil when capture_date is present")
        #expect(abs(parsed.timeIntervalSince(expected!)) < 0.001,
                "captureDate must equal the capture_date instant; got \(parsed)")
    }

    @Test("fractional-second capture_date parses to the exact instant")
    func captureDateFractionalSeconds() throws {
        let file = try parse("""
        {"format_version":1,"name":"t","records":[
          {"id":"cd-frac","content":"c","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "capture_date":"2026-06-20T14:30:00.750Z"}
        ]}
        """)
        let base = ISO8601DateFormatter().date(from: "2026-06-20T14:30:00Z")!
        let expected = base.addingTimeInterval(0.750)
        let parsed = try #require(file.records[0].captureDate)
        #expect(abs(parsed.timeIntervalSince(expected)) < 0.001,
                "fractional capture_date must carry the fractional second; got \(parsed)")
    }

    @Test("capture_date absent leaves captureDate nil")
    func captureDateAbsentIsNil() throws {
        let file = try parse("""
        {"format_version":1,"name":"t","records":[
          {"id":"cd-absent","content":"c","event_time":"2026-01-01T00:00:00Z","room":"rm"}
        ]}
        """)
        #expect(file.records[0].captureDate == nil,
                "captureDate must be nil when capture_date is absent")
    }

    @Test("malformed capture_date is a hard error naming the record index and id")
    func malformedCaptureDateError() {
        // "not-a-date" is not UTC ISO8601 — must throw adapterError
        // naming both the record and the field.
        let json = """
        {"format_version":1,"name":"t","records":[
          {"id":"cd-bad","content":"c","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "capture_date":"not-a-date"}
        ]}
        """
        do {
            _ = try parse(json)
            Issue.record("expected seedFileInvalid for malformed capture_date")
        } catch let VaultKitError.seedFileInvalid(message) {
            #expect(message.contains("capture_date"), "got: \(message)")
            #expect(message.contains("cd-bad"), "error must name the record id; got: \(message)")
        } catch {
            Issue.record("expected VaultKitError.seedFileInvalid; got \(error)")
        }
    }

    @Test("offset capture_date is rejected — UTC only for cross-port parity")
    func offsetCaptureDateRejected() {
        // Offset forms produce ambiguous milliseconds across time zones. The UTC-only
        // rule, matching event_time, lets every port use the same byte-for-byte parser
        // without a TZ library.
        let json = """
        {"format_version":1,"name":"t","records":[
          {"id":"cd-offset","content":"c","event_time":"2026-01-01T00:00:00Z","room":"rm",
           "capture_date":"2026-01-15T10:00:00+05:30"}
        ]}
        """
        do {
            _ = try parse(json)
            Issue.record("expected seedFileInvalid for offset capture_date")
        } catch let VaultKitError.seedFileInvalid(message) {
            #expect(message.contains("capture_date"), "got: \(message)")
        } catch {
            Issue.record("expected VaultKitError.seedFileInvalid; got \(error)")
        }
    }

    // MARK: — Pipeline tests (require estate + bridge)

    @Test("capture_date more than 24h in the future is a hard error — HLC poison gate")
    func futureCaptureDateRejected() throws {
        // A far-future capture_date would become the HLC physical time and
        // permanently advance the estate clock. Rejected in total validation;
        // historical dates pass untouched.
        let now = ISO8601DateFormatter().date(from: "2026-06-01T00:00:00Z")!
        let json = """
        {"format_version":1,"name":"cd-future","records":[
          {"id":"f1","content":"Future.","event_time":"2026-01-15T10:00:00Z","room":"rm",
           "capture_date":"9999-12-31T23:59:59Z"}
        ]}
        """
        #expect(throws: (any Error).self) {
            try JsonSeedFile.parse(data: Data(json.utf8), limits: .default, now: now)
        }
        // Within-skew (same day) passes.
        let ok = """
        {"format_version":1,"name":"cd-ok","records":[
          {"id":"f2","content":"Past.","event_time":"2026-01-15T10:00:00Z","room":"rm",
           "capture_date":"2026-05-31T10:00:00Z"}
        ]}
        """
        _ = try JsonSeedFile.parse(data: Data(ok.utf8), limits: .default, now: now)
    }

    @Test("mixed batch: per-record capture_dates override the import's now only where set")
    func mixedBatchCaptureDates() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = JsonImportBridge(kit: kit)

        let t1 = ISO8601DateFormatter().date(from: "2024-02-10T08:00:00Z")!
        let t2 = ISO8601DateFormatter().date(from: "2024-08-20T16:30:00Z")!

        // The import's now, after openEstate's open instant; mx2 (no
        // capture_date) is filed at it and the recall reads at it.
        let now = Date(timeIntervalSince1970: 1_790_000_000)
        let url = try tempSeedFile("""
        {"format_version":1,"name":"cd-mixed","records":[
          {"id":"mx1","content":"Stale item.","event_time":"2024-02-10T08:00:00Z","room":"rm",
           "capture_date":"2024-02-10T08:00:00Z"},
          {"id":"mx2","content":"Batch-clock item.","event_time":"2025-09-01T00:00:00Z","room":"rm"},
          {"id":"mx3","content":"Fresh item.","event_time":"2024-08-20T16:30:00Z","room":"rm",
           "capture_date":"2024-08-20T16:30:00Z"}
        ]}
        """)
        defer { try? FileManager.default.removeItem(at: url) }
        _ = try await bridge.importSeed(at: url, into: handle, now: now)

        let drawers = try await kit.recall(
            handle,
            RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full, limit: 10), now: now)

        let mx1 = try #require(drawers.first { $0.content == "Stale item." })
        let mx2 = try #require(drawers.first { $0.content == "Batch-clock item." })
        let mx3 = try #require(drawers.first { $0.content == "Fresh item." })

        // Per-record capture_date: exact pinned instant.
        #expect(abs(mx1.filedAt.timeIntervalSince(t1)) < 0.001,
                "mx1 filedAt must equal capture_date 2024-02-10; got \(mx1.filedAt)")
        #expect(abs(mx3.filedAt.timeIntervalSince(t2)) < 0.001,
                "mx3 filedAt must equal capture_date 2024-08-20; got \(mx3.filedAt)")
        // No capture_date: exactly the import's now.
        #expect(mx2.filedAt == now,
                "mx2 filedAt (no capture_date) must be the import's now; got \(mx2.filedAt)")
    }

    // MARK: — Golden pin (BOTH ports must agree on this exact value)
    //
    // Fixed inputs → fixed output. Every port must assert the same
    // filedAt millisecond value for the same seed.
    // Canonical seed: one record, capture_date "2026-01-15T10:00:00Z".
    // Expected filedAt: 2026-01-15T10:00:00Z
    //   = 1767225600 (2026-01-01 epoch s) + 14*86400 (Jan days) + 10*3600 (hours)
    //   = 1767225600 + 1209600 + 36000
    //   = 1768471200 Unix seconds
    //   = 1768471200000 milliseconds.

    @Test("golden-pin: capture_date '2026-01-15T10:00:00Z' → filedAt exactly that instant")
    func goldenPinCaptureDateFiledAt() async throws {
        let (kit, handle) = try await openEstate()
        let bridge = JsonImportBridge(kit: kit)

        // Batch now is a far-future value so any accidental fall-through
        // to batchNow would produce a clearly wrong filedAt.
        let batchNow = ISO8601DateFormatter().date(from: "2030-12-31T23:59:59Z")!

        let url = try tempSeedFile("""
        {"format_version":1,"name":"golden-pin","records":[
          {"id":"gp1","content":"Golden pin record.","event_time":"2026-01-15T10:00:00Z","room":"rm",
           "capture_date":"2026-01-15T10:00:00Z"}
        ]}
        """)
        defer { try? FileManager.default.removeItem(at: url) }
        _ = try await bridge.importSeed(at: url, into: handle, now: batchNow)

        // Recall at the batch now: at or after every write the import made.
        let drawers = try await kit.recall(
            handle,
            RecallFrame(filterChain: [.unconfirmed], hydrationLevel: .full, limit: 10), now: batchNow)
        let drawer = try #require(drawers.first { $0.content == "Golden pin record." })

        // 2026-01-15T10:00:00Z in milliseconds since Unix epoch.
        // Derivation: 2026-01-01 = 1767225600 s; +14 days = 1768435200 s;
        // +10 h = 1768471200 s = 1768471200000 ms.
        // This value is the golden pin shared across ports: each port must
        // produce the same filed_at from the same capture_date.
        let expectedMs: Int64 = 1_768_471_200_000
        let actualMs = Int64(drawer.filedAt.timeIntervalSince1970 * 1000)
        #expect(actualMs == expectedMs,
                "golden-pin: filedAt must be 2026-01-15T10:00:00Z (1768471200000 ms); got \(actualMs)")
    }
}
