// RecallSettingsTests.swift
//
// The recall effort and candidate pick server settings (RecallSettings.swift):
//
//   settings  — the two preferences rows read unset when absent, read every
//               value and refuse an unknown value with a typed error; the
//               kit's set persists to the estate's preferences table and
//               reads back, a fresh install (a restart) reads what was
//               written, a refused row installs unset; no estate refuses a set.
//   levels    — each level's limits through the director's resolution, the
//               manifest replacing a level's value and the 512 ceiling; the
//               BM25 list cap per level and its cut in the fetch.
//   pick      — the pool order of both picks on the shared cross-port
//               fixture (Tests/Conformance/cross_encoder_pool_pick_fixture.json,
//               Rust twin rust/tests/recall_settings_tests.rs).
//   director  — an applied rerank reports the level and the pick and runs the
//               level's limits; the score pick and a higher level change the
//               transcript the legacy + low fixture pins.
//
// This file holds the settings cases and the per-level BM25 cap; the pick cases are
// in CrossEncoderPoolPickTests.swift, the level limits, the fetch cut and the
// director cases in RecallEffortDirectorTests.swift.
//
// Rust twin: rust/tests/recall_settings_tests.rs.

import Foundation
import Testing
import LocusKit
import CorpusKit
import PersistenceKit
import PersistenceKitInMemory
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

private func provisionedEstate() async throws -> (GeniusLocusKit, EstateHandle, InMemoryStorage) {
    let kit = GeniusLocusKit()
    let storage = InMemoryStorage(configuration: EstateConfiguration(estateID: UUID(), backend: .inMemory))
    let handle = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage, owner: OwnerCredentials(ownerIdentifier: "recall-settings-tests"),
        params: EstateProvisionParams(estateName: "RecallSettings", kind: .glk, zoomWindowLow: 1, zoomWindowHigh: 10,
                                      frameworkProfile: "KnowledgeWork", syncMode: .none, lifetime: .ephemeral), now: fixedReferenceTime)
    return (kit, handle, storage)
}

@Suite("Recall settings")
struct RecallSettingsRowTests {

    @Test("an absent row is unset: low and score")
    func unset() async throws {
        let (kit, handle, _) = try await provisionedEstate()
        let settings = try await RecallSettings.read(from: try await kit.preferenceTable(for: handle))
        #expect(settings == .unset)
        #expect(settings.effectiveEffort == .low)
        #expect(settings.effectivePick == .score)
        #expect(try RecallSettings.from(rows: [:]) == .unset)
    }

    @Test("every value reads")
    func values() throws {
        for level in CrossEncoderEffort.allCases {
            for pick in CrossEncoderCandidatePick.allCases {
                #expect(try RecallSettings.from(rows: [.recallEffort: level.rawValue, .recallCandidatePick: pick.rawValue])
                        == RecallSettings(effort: level, candidatePick: pick))
            }
        }
    }

    @Test("an unknown level or pick is refused with a typed error naming the key")
    func unknownRefused() throws {
        #expect(throws: RecallSettingsError.unknownEffort("max")) { try RecallSettings.from(rows: [.recallEffort: "max"]) }
        #expect(throws: RecallSettingsError.unknownCandidatePick("hit_rate")) {
            try RecallSettings.from(rows: [.recallCandidatePick: "hit_rate"])
        }
        #expect(throws: RecallSettingsError.unknownEffort("LOW")) { try RecallSettings.effort(named: "LOW") }
        #expect(throws: RecallSettingsError.unknownCandidatePick("")) { try RecallSettings.candidatePick(named: "") }
        #expect(RecallSettingsError.unknownEffort("3").description == "recall.effort must be low, medium, high or ultra")
        #expect(RecallSettingsError.unknownCandidatePick("x").description == "recall.candidate_pick must be score or legacy")
        #expect(RecallSettingsError.notPersisted.description == "recall settings have no estate in this server")
    }

    @Test("the kit's set persists to the table and reads back; a restart installs it; no estate refuses")
    func kitRoundTrip() async throws {
        let unpersisted = GeniusLocusKit()
        await #expect(throws: RecallSettingsError.notPersisted) { try await unpersisted.setRecallEffort(.high, now: fixedNow) }
        #expect(await unpersisted.recallSettings == .unset)

        let (kit, handle, storage) = try await provisionedEstate()
        try await kit.installRecallSettings(for: handle)
        #expect(await kit.recallSettings == .unset)
        #expect(try await kit.setRecallEffort(.ultra, now: fixedNow) == RecallSettings(effort: .ultra, candidatePick: nil))
        #expect(try await kit.setCandidatePick(.legacy, now: fixedNow) == RecallSettings(effort: .ultra, candidatePick: .legacy))
        #expect(await kit.recallSettings == RecallSettings(effort: .ultra, candidatePick: .legacy))
        let table = EstatePreferenceTable(storage: storage)
        #expect(try await table.value(.recallEffort) == "ultra")
        #expect(try await table.value(.recallCandidatePick) == "legacy")

        // A restart: a fresh install on the same estate reads the rows.
        await kit.setRecallSettings(.unset)
        try await kit.installRecallSettings(for: handle)
        #expect(await kit.recallSettings == RecallSettings(effort: .ultra, candidatePick: .legacy))
        #expect(try await kit.persistedRecallSettings() == RecallSettings(effort: .ultra, candidatePick: .legacy))

        // A refused row installs unset and is reported.
        try await table.set(.recallEffort, to: "extreme", now: fixedNow)
        await #expect(throws: RecallSettingsError.unknownEffort("extreme")) { try await kit.installRecallSettings(for: handle) }
        #expect(await kit.recallSettings == .unset)
    }

    @Test("the BM25 list cap per level: 64, 128, 256, 512, never below frontierK")
    func bm25Cap() {
        #expect(CrossEncoderEffort.allCases.map { RecallSettings.bm25ListCap(effort: $0, frontierK: 64) } == [64, 128, 256, 512])
        #expect(RecallSettings.bm25ListCap(effort: .low, frontierK: 80) == 80)
        #expect(RecallSettings.bm25ListCap(effort: .medium, frontierK: 256) == 256)
        #expect(RecallSettings.bm25ListCap(effort: .ultra, frontierK: 256) == 512)
    }
}
