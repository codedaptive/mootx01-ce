// EstateSettingTests.swift
//
// The estate settings in the preferences table (EstatePreferenceTable.swift,
// `EstateSettingKeys`) and the upgrade's manifest fold
// (ManifestPreferenceFold.swift):
//
//   table     — each setting key reads back what was written, the keyed
//               families read by prefix, an overwrite replaces the value, an
//               estate without the table reads every setting unset; a key
//               outside the declared set (a Jev row, a closed row, a
//               calibration key, a bare prefix) is refused with nothing
//               written.
//   readers   — every moved preference reads and writes through the table:
//               the switch, the fact confidence floor, the modes config and
//               the two preferred-worker families land as table rows, the
//               manifest holds none of them, and a manifest row alone is not
//               read (no fallback).
//   fold      — on a SQLite fixture estate whose manifest holds every moved
//               kind, the fold keeps a value the
//               table already holds, removes the moved manifest rows and
//               leaves the others; a second run finds nothing and writes
//               nothing.
//   guards    — the reads are guarded as the writes are (no Jev, closed or
//               level row reads through them); the key guard gives one answer
//               per key in both ports (the shared vector,
//               `estateSettingKeyVector`); the manifest-row removal refuses
//               identity keys; the handle-scoped manifest writer refuses a
//               setting key.
//   failures  — a failed table write leaves the manifest unchanged; a failed
//               manifest removal leaves every value in the table and the rerun
//               finishes; a table row whose value does not read as text is
//               kept, not written over.
//
// This file holds the table cases and the helpers the suites share; the readers
// are in EstateSettingReaderTests.swift, the fold in ManifestPreferenceFoldTests.swift,
// the guards and failures in EstateSettingGuardTests.swift.
//
// Rust twin: rust/tests/estate_setting_tests.rs.

import Foundation
import Testing
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SQLite3
@testable import GeniusLocusKit

let laterNow = Date(timeIntervalSince1970: 1_790_000_600)

func memoryTable() -> EstatePreferenceTable {
    EstatePreferenceTable(storage: InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory)))
}

@Suite("Estate settings — the table surface", .scratchDirectory)
struct EstateSettingTableTests {
    @Test("each setting reads back, families read by prefix, an overwrite replaces, no table reads unset")
    func roundTrip() async throws {
        let table = memoryTable()
        #expect(try await table.setting("consolidation") == nil)
        #expect(try await table.settings(prefix: EstateSettingKeys.featurePreferencePrefix).isEmpty)
        for key in EstateSettingKeys.exact { try await table.setSetting(key, to: "v-\(key)", now: fixedNow) }
        try await table.setSetting("feature_preference.lattice-score", to: #"{"a":1}"#, now: fixedNow)
        try await table.setSetting("device_execution.phone.lattice-score", to: #"{"b":2}"#, now: fixedNow)
        for key in EstateSettingKeys.exact { #expect(try await table.setting(key) == "v-\(key)") }
        #expect(try await table.settings(prefix: EstateSettingKeys.featurePreferencePrefix)
                == ["feature_preference.lattice-score": #"{"a":1}"#])
        #expect(try await table.settings(prefix: EstateSettingKeys.deviceExecutionPrefix)
                == ["device_execution.phone.lattice-score": #"{"b":2}"#])
        try await table.setSetting("consolidation", to: "off", now: laterNow)
        #expect(try await table.setting("consolidation") == "off")
        // The closed rows and the settings do not see each other.
        #expect(try await table.values().isEmpty)
    }

    @Test("a key outside the declared set is refused with nothing written")
    func refusesOtherKeys() async throws {
        let table = memoryTable()
        for key in ["fact_judge_jev.key", "fact_judge_jev.switch", "recall.effort", "fact_extraction.level.person_name",
                    "lane_weights", "embedding_provider", "feature_preference.", "device_execution.", "preferences.settings_imported"] {
            await #expect(throws: EstateSettingError.notASetting(key)) {
                try await table.setSetting(key, to: "x", now: fixedNow)
            }
            await #expect(throws: EstateSettingError.notASetting(key)) {
                try await table.setSettings([("consolidation", "off"), (key, "x")], now: fixedNow)
            }
        }
        #expect(try await table.setting("consolidation") == nil)
        #expect(try await table.exists() == false)
        #expect(EstateSettingError.notASetting("lane_weights").description == "'lane_weights' is not an estate setting")
    }

    @Test("the declared keys are the nine preference keys, the floor and the modes config")
    func declaredKeys() {
        #expect(EstateSettingKeys.exact == EstatePreferenceKey.allCases.map(\.rawValue) + ["fact_confidence_floor", "modes_config"])
        #expect(EstateSettingKeys.prefixes == ["feature_preference.", "device_execution."])
        #expect(EstateSettingKeys.contains("device_execution.mac.fact-extraction"))
        #expect(!EstateSettingKeys.contains("fact_extraction.judge"))
    }
}
