// DutyKind.swift — the duties with a queued form: the patient form of the
// estate's row-debt duties.
//
// Each duty runs on the shared per-estate `queue.sqlite` (the same
// PersistenceKit backend the encode and dreaming streams use), one
// stream per duty:
//
//   duty-span-encode      one batch of `runSpanEncodeBatch`
//   duty-subject-backfill one batch of `subjectBackfillSweep`
//   duty-facts-backfill   one pass of `backfillSSCFacts`
//   duty-fact-extraction  one batch of `runFactExtractionBatch`
//   duty-retrain-basis    one `reindexCorpus`
//   duty-anomaly-sweep    one batch of `runAnomalySweepBatch` (containers)
//   duty-chest-rebin      one batch of `runChestRebinBatch` (rooms)
//
// A duty job means "pay one batch of this estate's debt for this duty". The
// debt predicate (bit 27 clear, subject NULL, ssc_facts NULL, bit 28 clear)
// is the cursor: a batch is idempotent, so a job reclaimed after a crash
// simply runs again and the estate converges. Each batch body is the inline
// function that implements it.
//
// Producer: `enqueueDuty` sends one job when the estate owes work on that
// duty and this process has not already queued one (single occupancy per
// estate and duty; a duplicate after a restart is harmless because batches
// are idempotent). Drainer: `drainDuty` claims the stream's jobs under the
// stream's claim lease (DutyClaimLease.swift), runs one batch for them,
// replies done, and re-enqueues while debt remains so the stream carries the
// work forward. A claim left by a process that died is reclaimed when the
// next process mounts the queue. `signalTick` enqueues every owed resident
// duty and the host's duty worker drains them, so the resident pays debt
// through the queue on its ordinary cadence; `payDutyUntilSettled` is the
// settle loop, the bulk path (`mootx01 drain`, `mootx01 upgrade`).
// "Impatient" names only the single-record write mode, never a duty
// (§ DUTY_LIFECYCLE).

import Foundation
import CorpusKitProviders
import LocusKit
import MootProductIdentity
import OSLog
import QueueKit
import SubstrateTypes

/// The duties with a queued form. The raw value is the stream suffix and the
/// `duty` extension on every job.
public enum DutyKind: String, CaseIterable, Sendable, Codable {
    case spanEncode = "span-encode"
    case subjectBackfill = "subject-backfill"
    case factsBackfill = "facts-backfill"
    case factExtraction = "fact-extraction"
    case wingLexicon = "wing-lexicon"
    case latticeScore = "lattice-score"
    case roomTopics = "room-topics"
    case retrainBasis = "retrain-basis"
    /// Container-cohesion anomaly scoring for containers touched since
    /// their last scoring (GeniusLocusKit+anomalyFlagSweep.swift); debt is the owed
    /// container count.
    case anomalySweep = "anomaly-sweep"
    /// Whole-room re-bin of rooms holding a container at or above
    /// `ChestPlacement.capacity` (ChestRebin.swift); debt is the owed room
    /// count. ADR-026.
    case chestRebin = "chest-rebin"
    case rootRebuild = "root-rebuild"

    /// The QueueKit stream this duty's jobs ride.
    public var streamID: StreamID { StreamID(rawValue: "duty-" + rawValue) }

    /// Duties whose debt the resident pays on its own cadence. The retrain
    /// is queued from here while the census says it is owed, unless the last
    /// retrain on this open degraded (`enqueueOwedDuties`); the dreaming
    /// theta hook and the upgrade request it directly.
    public static let residentDuties: [DutyKind] = [.spanEncode, .subjectBackfill, .factExtraction, .wingLexicon, .latticeScore, .roomTopics, .chestRebin, .anomalySweep, .retrainBasis, .rootRebuild]

    /// The duties whose batch settles the census count itself instead of
    /// marking the duty for a full recount: the scope-list duties scope by
    /// scope (`dutyScopePaid`), the anomaly sweep, whose count is its
    /// retained owed set, by what the batch scored (`runAnomalySweepBatch`
    /// reports it through `dutyBatchPaid`), and the retrain, which a
    /// completed retrain settles to 0 (`recordRetrainOutcome`).
    var settlesOwnCensus: Bool {
        self == .roomTopics || self == .wingLexicon || self == .anomalySweep || self == .retrainBasis
    }
}
