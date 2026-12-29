// NeuronKit+DreamingDaemon.swift
//
// The dreaming-daemon facade entry point of `NeuronKit` (NeuronKit.swift).

import Foundation
import EideticLib

// MARK: - Autonomic surface: dreaming daemon

public extension NeuronKit {

    /// Construct a dreaming daemon over the supplied substrate seams
    /// (NEURONKIT_SPEC § 5 B-1). This is the facade entry point: the
    /// daemon's own `registerDreamingPolicy(...)` and
    /// `triggerDreamingCycle(now:sessionID:)` methods are the spec's registration
    /// and on-demand-trigger API.
    ///
    /// The daemon talks to the substrate only through these seams (B-1):
    /// `reader` for the reads it mines; `sink` for `propose`, `recordCycleDiary`,
    /// `pruneRecallTraces`, `retireTunnel`, and the cycle markers
    /// `dreamCycleWillStart` / `dreamCycleDidEnd`; `policyStore` for the
    /// manifest-resident policy; `rewardSource` for the reward signal; and `bandit` for the
    /// Thompson-Sampling Beta trigger-mode selector (trigger modes: NEURONKIT_SPEC § 12.7).
    ///
    /// - Parameters:
    ///   - reader: substrate read seam.
    ///   - sink: proposals, cycle diary/markers, recall-trace pruning, and tunnel retirement.
    ///   - policyStore: manifest-resident policy + bandit persistence seam.
    ///   - rewardSource: reward-signal seam. Defaults to the
    ///     single-source `RecallTraceRewardSource` (`RecallTraceItem.used`).
    ///   - triggerMode: initial trigger mode before the bandit learns.
    ///     Defaults to `.timer`.
    ///   - bandit: Thompson-Sampling Beta bandit that selects the trigger
    ///     mode each cycle. Defaults to a fresh uniform-prior bandit.
    /// - Returns: a configured `DreamingDaemon`.
    static func dreamingDaemon(
        reader: DreamingSubstrateReader,
        sink: DreamingProposalSink,
        policyStore: DreamingPolicyStore,
        rewardSource: RewardSource = RecallTraceRewardSource(),
        triggerMode: DreamingTriggerMode = .default,
        bandit: SolverBandit = SolverBandit()
    ) -> DreamingDaemon {
        DreamingDaemon(
            reader: reader,
            sink: sink,
            rewardSource: rewardSource,
            policyStore: policyStore,
            triggerMode: triggerMode,
            bandit: bandit
        )
    }
}
