// SensitivityOutboundTests.swift
//
// The outbound half of the sensitivity ceiling (S-290; LOCUSKIT_SPEC
// § FACT_SOURCE_REGRADE, both ports): the filter every `observe` subscription
// on `SensitivityFilteredStorage` passes through, the retraction tombstones
// `retractAndLowerCeiling` fans out to every live drawers subscription, and
// the one ceiling the observer and both row stores read.
// The shared-vector readers run `outbound` and `retractionIDs` from
// `Tests/Conformance/sensitivity_ceiling_v1.json`.
// Rust twin: `rust/tests/sensitivity_outbound_tests.rs`, paired by name (R-14),
// except the Rust-only `a_drawers_subscription_ends_when_every_handle_to_its_storage_is_dropped`:
// the Rust worker holds the storage seam weakly; in that test dropping the
// storage handles closes the upstream. Swift's forwarding task is cancelled by
// `onTermination` or ends when its upstream finishes, not on a storage drop.
// The Rust file also contains the twins of `SensitivityRetractionIDTests`.
//
// Most tests drive the wrapper over a test storage whose observer hands each
// `observe` call an upstream the test feeds and finishes, so the exact events
// and the end of an upstream are under the test's control. The real SQLite
// tests use the backend's own observer. Expected events wake continuations,
// with a hang guard for those waits; live-output absence checks use a
// timed observation window.

import Foundation
import os
import Testing
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
@testable import LocusKit

@Suite("SensitivityOutboundTests", .scratchDirectory)
struct SensitivityOutboundTests {

    // MARK: - Shared-vector readers

    @Test func everyOutboundCasePassesSuppressesOrTombstonesAsTheSharedListSays() async throws {
        let vector = try OutboundVector.load()
        #expect(vector.tables.count == 6, "the six ceiling-scoped tables")
        #expect(vector.outbound.count == 37, "the shared list's outbound cases")
        let f = try await Fixture()
        for item in vector.outbound {
            let tier = try #require(AdjectiveSensitivity(rawValue: item.ceiling), "\(item.name): a ceiling is a tier")
            let ceiling = SensitivityFilteredStorage(wrapping: f.storage, ceiling: tier, now: TestInstant.clock)
            let event: StorageEvent = switch item.event {
            case "insert": .insert
            case "update": .update
            default: .delete
            }
            for table in vector.tables {
                let label = "\(item.name) / \(table)"
                let key = UUID()
                if item.valuesless {
                    switch item.held {
                    case .noRow: break
                    case .noBitmap: try await store(f.inner, table, key, nil)
                    case .bits(let bits): try await store(f.inner, table, key, bits)
                    }
                }
                let sent = change(table, event, key, item.valuesless ? nil : row(key, item.sent))
                let feed = f.observer.feed(table)
                feed.yield(sent)
                feed.finish()
                let received = await observe(ceiling, table).drain(label)
                switch item.expect {
                case "pass":
                    #expect(received.count == 1, "\(label): one change passes: \(received)")
                    expectUnchanged(received.first, sent, label)
                case "suppress":
                    #expect(received.isEmpty, "\(label): nothing reaches the output: \(received)")
                case "tombstone":
                    #expect(received.count == 1, "\(label): exactly one tombstone: \(received)")
                    expectTombstone(received.first, table, key, label)
                default:
                    Issue.record("\(label): unknown expectation \(item.expect)")
                }
            }
        }
    }

    @Test func everyRetractionIdCaseNamesTheKeyTheSharedListSays() async throws {
        let vector = try OutboundVector.load()
        #expect(vector.retractionIDs.count == 6, "the shared list's retraction id cases")
        for item in vector.retractionIDs {
            var values: [String: TypedValue] = ["adjectiveBitmap": .bitmap(restricted)]
            switch item.idType {
            case "text", "empty": values["id"] = .text(try #require(item.id, "\(item.name)"))
            case "uuid": values["id"] = .uuid(try #require(UUID(uuidString: item.id ?? ""), "\(item.name)"))
            case "absent": break
            default: Issue.record("\(item.name): unknown idType \(item.idType)")
            }
            let f = try await Fixture(rows: HeldRows(table: "drawers", rows: [StorageRow(values: values)]))
            let ceiling = SensitivityFilteredStorage(wrapping: f.storage, ceiling: .secret, now: TestInstant.clock)
            f.observer.feed("drawers")
            let output = observe(ceiling, "drawers", [.delete])
            if item.expect == "missingRowIdentifier" {
                await #expect(throws: SensitivityRetractionError.missingRowIdentifier(table: "drawers"), "\(item.name): refused") {
                    try await ceiling.retractAndLowerCeiling(to: .elevated, tables: ["drawers"])
                }
            } else {
                try await ceiling.retractAndLowerCeiling(to: .elevated, tables: ["drawers"])
                let key = try #require(UUID(uuidString: item.expect), "\(item.name): expected key")
                expectTombstone(await output.next(item.name), "drawers", key, item.name)
            }
            #expect(ceiling.syncCeiling == .elevated, "\(item.name): the ceiling is lowered")
            await output.quiet("\(item.name): no further tombstone")
        }
    }
}
