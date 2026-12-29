// DreamingDaemon+PureHelpers.swift
//
// The deterministic static helpers of `DreamingDaemon` (DreamingDaemon.swift).

import Foundation
import GeniusLocusKit
import IntellectusLib
import SubstrateTypes

extension DreamingDaemon {
    // MARK: - Pure helpers (deterministic)

    /// The agent name the cycle diary entries are filed under.
    static let agentName = "dreaming-daemon"

    /// The wing the cycle diary entries are filed under, following the
    /// `wing_<agentName>` convention DiaryEntry documents.
    static let diaryWing = "wing_dreaming-daemon"

    /// Canonical, order-independent key for a candidate endpoint pair, so
    /// A↔B and B↔A collapse to one candidate (matches the Tunnel
    /// symmetric-id spirit). Delegates to `DreamingDecision`.
    static func candidateKey(_ a: RowID, _ b: RowID) -> String {
        DreamingDecision.candidateKey(a, b)
    }

    /// Candidate key for an existing Tunnel, or `nil` when the tunnel is
    /// not a drawer-to-drawer link (room-level tunnels have nil drawer
    /// ids and cannot duplicate a drawer-pair candidate).
    static func tunnelKey(_ tunnel: Tunnel) -> String? {
        guard let a = tunnel.sourceDrawerId, let b = tunnel.targetDrawerId else { return nil }
        return candidateKey(a, b)
    }

    /// InfoNCE-inspired contrastive confidence in `[0, 1]` (step 3).
    ///
    /// The positive logit is the mean derived reward of the candidate's
    /// evidence targets; the negative logit is the `minSuccessRate`
    /// baseline. A two-way softmax over (positive, negative) at
    /// `temperature` gives the confidence — high when the candidate's
    /// rows were acted on (reward near 1), low when they were ignored
    /// (reward near 0). A candidate with no evidence scores 0. Delegates to
    /// `DreamingDecision`.
    static func contrastiveConfidence(
        evidenceTargets: [RowID],
        rewardByTarget: [RowID: Float],
        baseline: Float
    ) -> Float {
        DreamingDecision.contrastiveConfidence(
            evidenceTargets: evidenceTargets,
            rewardByTarget: rewardByTarget,
            baseline: baseline)
    }
}
