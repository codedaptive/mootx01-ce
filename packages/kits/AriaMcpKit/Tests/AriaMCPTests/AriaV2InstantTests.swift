// AriaV2InstantTests.swift
//
// The caller-instant accept set against the shared fixture
// Tests/Conformance/aria_v2_instant_accept_set.json. Every accepted spelling
// lands on the fixture's epoch millisecond; every refused spelling (among
// them single-digit fields, a 2-digit year, lowercase z, GMT, Zjunk, hour 24,
// +25:00 and 2020-02-30, all of which ISO8601DateFormatter accepts) is nil.

import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
import AriaMCPTestSupport
@testable import AriaMCP
import SubstrateTypes
import ServingLib

@Suite("ARIA v2 instant accept set")
struct AriaV2InstantTests {

    private func fixture() throws -> [String: JSONValue] {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../Conformance/aria_v2_instant_accept_set.json")
            .standardizedFileURL
        return try JSONValue.parse(Data(contentsOf: url)).objectValue ?? [:]
    }

    @Test("every accepted spelling parses to the fixture's millisecond")
    func acceptedSpellings() throws {
        let accepted = try fixture()["accepted"]?.arrayValue ?? []
        #expect(accepted.count >= 10)
        for entry in accepted {
            let object = entry.objectValue ?? [:]
            let text = object["text"]?.stringValue ?? ""
            let fraction = object["fraction"]?.boolValue ?? false
            let expected = object["millis"]?.integerValue
            #expect(AriaV2Instant.millis(text, fraction: fraction) == expected, "\(text)")
            #expect(AriaV2Instant.date(text, fraction: fraction)
                .map { EpochMillis.from($0) } == expected, "\(text) as Date")
        }
    }

    private struct EpochMillisCase: Decodable { let label: String; let text: String; let millis: Int64 }
    private struct EpochMillisFixture: Decodable { let cases: [EpochMillisCase] }

    /// The caller string through the Swift ARIA parser and back through the
    /// kits' narrowing lands on the shared fixture's millisecond
    /// (libs/SubstrateTypes/Tests/Conformance/epoch_millis_rounding.json).
    @Test("every rounding-fixture caller string lands on its millisecond through the parser and EpochMillis")
    func epochMillisRoundingFixture() throws {
        let url = URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .appendingPathComponent("../../../../libs/SubstrateTypes/Tests/Conformance/epoch_millis_rounding.json")
            .standardizedFileURL
        let cases = try JSONDecoder().decode(EpochMillisFixture.self, from: Data(contentsOf: url)).cases
        #expect(cases.count >= 50)
        for entry in cases {
            #expect(AriaV2Instant.millis(entry.text, fraction: true) == entry.millis, "\(entry.label): \(entry.text)")
            #expect(AriaV2Instant.date(entry.text, fraction: true).map(EpochMillis.from) == entry.millis,
                    "\(entry.label): \(entry.text) as Date")
        }
    }

    @Test("every refused spelling is refused")
    func refusedSpellings() throws {
        let refused = try fixture()["refused"]?.arrayValue ?? []
        #expect(refused.count >= 30)
        for entry in refused {
            let object = entry.objectValue ?? [:]
            let text = object["text"]?.stringValue ?? ""
            let fraction = object["fraction"]?.boolValue ?? true
            #expect(AriaV2Instant.millis(text, fraction: fraction) == nil, "\(object["label"]?.stringValue ?? text)")
        }
    }

    @Test("the event-window bound reads the same accept set, date-only as a UTC day")
    func eventWindowBound() {
        #expect(AriaV2EventWindow.parseBound("2020-02-30", endOfDay: false) == nil)
        #expect(AriaV2EventWindow.parseBound("2026-10-05T10:00:00Zjunk", endOfDay: false) == nil)
        #expect(AriaV2EventWindow.parseBound("2026-10-05T10:00:00+05:00", endOfDay: false)
            == Date(timeIntervalSince1970: 1_791_176_400))
        #expect(AriaV2EventWindow.parseBound(" 2026-10-05 ", endOfDay: true)
            == Date(timeIntervalSince1970: 1_791_244_799.999))
    }

    /// A lens instant goes through the accept set at the dispatcher:
    /// `moot_lens_drift` with `splitAt` on a day the month does not have is
    /// the lens refusal, while a real day runs. ISO8601DateFormatter rolls
    /// 2020-02-30 into March, which would run the lens.
    @Test("a lens instant outside the accept set is refused at the dispatcher")
    func lensInstantIsRefused() async throws {
        let kit = GeniusLocusKit()
        let owner = OwnerCredentials(ownerIdentifier: "aria-v2-instant-lens")
        let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
        _ = try await LocusKit.Estate.create(storage: storage, owner: owner, now: pinnedCaptureInstant)
        let handle = try await kit.open(storage: storage, owner: owner,
                                        identityKeyStore: InMemoryEstateIdentityKeyStore(), now: pinnedCaptureInstant)
        let dispatcher = ToolDispatcher(kit: kit, handle: handle, environment: ["MOOTX01_VAULT": "1"])
        let valid = try await dispatcher.dispatch(
            name: "moot_lens_drift", arguments: .object(["splitAt": .string("2020-03-01T00:00:00Z")]))
        #expect(valid.objectValue?["isError"] == .bool(false), "a real day runs the lens: \(valid)")
        let rolled = try await dispatcher.dispatch(
            name: "moot_lens_drift", arguments: .object(["splitAt": .string("2020-02-30T00:00:00Z")]))
        #expect(rolled.objectValue?["isError"] == .bool(true), "\(rolled)")
        #expect(rolled.objectValue?["structuredContent"]?.objectValue?["error"]?.objectValue?["code"]
            == .string("lens_unavailable"))
    }

    /// Temporal recall's from/to: a real date-only passes through, an instant
    /// is handed down in UTC with its offset applied (CognitionKit reads only
    /// `YYYY-MM-DDTHH:MM:SSZ`).
    @Test("temporal recall bounds are normalized to the UTC second shape")
    func temporalBoundNormalizes() throws {
        #expect(try AriaV2RecallLensRequest.temporalBound("2026-10-05", key: "from") == "2026-10-05")
        #expect(try AriaV2RecallLensRequest.temporalBound("2026-10-05T10:00:00+05:00", key: "from") == "2026-10-05T05:00:00Z")
        #expect(try AriaV2RecallLensRequest.temporalBound("2026-10-05T23:30:00-01:00", key: "to") == "2026-10-06T00:30:00Z")
        #expect(try AriaV2RecallLensRequest.temporalBound(nil, key: "to") == nil)
        #expect(AriaV2Instant.utcSecondString(millis: -62167219200000) == "0000-01-01T00:00:00Z")
        #expect(AriaV2Instant.utcSecondString(millis: -1) == "1969-12-31T23:59:59Z")
    }
}
