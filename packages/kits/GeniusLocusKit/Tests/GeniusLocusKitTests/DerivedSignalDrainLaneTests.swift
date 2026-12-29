// DerivedSignalDrainLaneTests.swift
// The derived-signal lanes of drainStatuses render only while a Corpus is registered.

import Testing
import Foundation
import LocusKit
import CorpusKit
import CorpusKitProviders
import CorpusKitWholeRecordDense
@testable import CorpusKit
import SynapseKit
import PersistenceKit
import PersistenceKitInMemory
import IntellectusLib
import GeniusLocusKitSchemaMigrations
import GeniusLocusKitTestSupport
@testable import GeniusLocusKit

/// The derived-signal lanes of `drainStatuses`: rendered while a Corpus is
/// registered, absent on a bare estate, idle when nothing is owed, and never a
/// reason for `encodeSettled` to read false. Twin of Rust
/// `derived_signal_lanes_render_with_a_corpus_only`.
@Suite("Derived-signal drain lanes")
struct DerivedSignalDrainLaneTests {
    private static let laneNames = [
        DrainStatus.retrainBasisName, DrainStatus.wingLexiconName,
        DrainStatus.roomTopicsName, DrainStatus.latticeScoreName,
    ]

    @Test("the four derived-signal lanes render idle with a corpus and are absent on a bare estate")
    func lanesRenderWithCorpusOnly() async throws {
        let (bare, bareHandle) = try await openBareEstate()
        let bareNames = Set(try await bare.drainStatuses(bareHandle, now: fixedReferenceTime).map(\.name))
        for name in Self.laneNames {
            #expect(!bareNames.contains(name), "\(name) must not render without a corpus")
        }

        let (kit, handle) = try await openEstateWithDeterministicCorpusNoIngest()
        let drains = try await kit.drainStatuses(handle, now: fixedReferenceTime)
        for name in Self.laneNames {
            let lane = try #require(drains.first { $0.name == name }, "\(name) lane must render with a corpus")
            #expect(lane.pending == 0, "\(name) owes nothing on an empty estate")
            #expect(!lane.isDraining)
            #expect(lane.detail?.hasPrefix("signal: ") == true)
        }
        #expect(DrainStatus.encodeSettled(drains), "the derived-signal lanes never gate the encode barrier")
        #expect(try await kit.reclaimStaleDutyJobs(for: handle) == 0, "nothing is claimed on a fresh estate")
    }

    /// A census reading stamped at T, read by `drainStatuses(_:now:)` at
    /// T + 12.345 s, reports its age as 12 whole seconds: the lane ages are
    /// taken at the caller's instant, not the clock's. Twin of Rust
    /// `drain_statuses_at_ages_the_census_at_the_passed_instant`.
    @Test("drainStatuses ages the census at the passed instant")
    func drainStatusesAgesTheCensusAtThePassedInstant() async throws {
        let stamped = Date(timeIntervalSince1970: 1_709_620_000)
        let (kit, handle) = try await openEstateWithDeterministicCorpusNoIngest()
        _ = try await kit.dutyDebt(.wingLexicon, in: handle, now: stamped)
        let drains = try await kit.drainStatuses(handle, now: stamped.addingTimeInterval(12.345))
        let lexicon = try #require(drains.first { $0.name == DrainStatus.wingLexiconName })
        #expect(lexicon.detail == "signal: ppmi wing lexicon, census 12s ago")
    }
}
