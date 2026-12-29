// GovernorDaemonSeams.swift
//
// The readers, sinks and stores `AutonomicGovernor` builds its daemons from, beside `GovernorSubstrate` (GovernorSubstrate.swift).

import Foundation
import GeniusLocusKit
import LocusKit
import struct SubstrateTypes.AuditEvent

/// The readers, sinks and stores the governor builds its dreaming and
/// maintenance daemons from.
struct GovernorDaemonSeams: Sendable {
    let dreamingReader: any DreamingSubstrateReader
    let dreamingSink: any DreamingProposalSink
    let rewardSource: any RewardSource
    let dreamingPolicyStore: any DreamingPolicyStore
    /// Nil skips the auto-reindex gate each cycle.
    let growthProbe: (any CorpusGrowthProbe)?
    /// Nil disables the THETA basis-retrain duty.
    let thetaRetrainHook: (any ThetaBasisRetrainHook)?
    let maintenanceReader: any MaintenanceSubstrateReader
    let maintenanceSink: any MaintenanceProposalSink
    let maintenancePolicyStore: any MaintenancePolicyStore
    /// Nil disables the daily timing-derivation health duty.
    let performanceHealthDuty: (any PerformanceHealthDuty)?

    /// The production adapters over `kit` and `handle`, as the public governor
    /// init wires them.
    ///
    /// Policy, bandit and daemon cycle state persist to the estate manifest, so
    /// a restart continues from the prior run's state instead of re-discovering
    /// and re-proposing. The stores read and write through GeniusLocusKit's
    /// handle-scoped meta verbs (`kit.meta(in:key:)` / `kit.setMeta(in:key:value:)`),
    /// keeping NeuronKit's reach B-1-compliant.
    ///
    /// AUTO-REINDEX: an `EstateCorpusGrowthProbe` retrains distributional
    /// embedding bases when corpus growth crosses the threshold.
    ///
    /// THETA-RETRAIN: an `EstateThetaBasisRetrainHook` refreshes the embedding
    /// basis on the THETA cadence (daily) when vocabulary drift warrants it. The
    /// daemon applies the same drift gate as the ALPHA growth probe: if ALPHA has
    /// kept the basis current the THETA fire is skipped; if ALPHA has been failing
    /// or the estate is quiescent, THETA acts as the backstop.
    ///
    /// PERFORMANCE HEALTH: an `EstatePerformanceHealthDuty` pages the estate audit
    /// log, derives INGEST/CYCLE timing samples, and persists them via the
    /// Intellectus → PersistenceStatsSink write path on a 24 h cadence.
    static func estate(kit: GeniusLocusKit, handle: EstateHandle) -> GovernorDaemonSeams {
        GovernorDaemonSeams(
            dreamingReader: EstateDreamingReader(handle: handle, kit: kit),
            dreamingSink: EstateDreamingSink(handle: handle, kit: kit),
            rewardSource: RecallTraceRewardSource(),
            dreamingPolicyStore: EstateManifestDreamingPolicyStore(handle: handle, kit: kit),
            growthProbe: EstateCorpusGrowthProbe(handle: handle, kit: kit),
            thetaRetrainHook: EstateThetaBasisRetrainHook(handle: handle, kit: kit),
            maintenanceReader: EstateMaintenanceReader(handle: handle, kit: kit),
            maintenanceSink: EstateMaintenanceSink(handle: handle, kit: kit),
            maintenancePolicyStore: EstateManifestMaintenancePolicyStore(handle: handle, kit: kit),
            performanceHealthDuty: EstatePerformanceHealthDuty(handle: handle, kit: kit))
    }
}
