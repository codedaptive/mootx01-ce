// DreamingDecision.swift
//
// The DETERMINISTIC DECISION CORE of the dreaming daemon's seven-step
// tick (steps 3–6; NEURONKIT_SPEC § 12.5), factored out of `DreamingDaemon`
// so it is a pure function of pre-gathered inputs — no actor, no seam I/O,
// no clock, no `Date()`. Conformance-gated against shared fixtures.
//
// What stays in the actor: the async seam reads (dreaming queue drain,
// co-recall window accumulation, recall traces for reward, existing tunnels),
// the per-target reward reduction, dreamed-tunnel writes and proposal emission,
// the diary write, and the across-cycle state (`consolidated`, `proposedKeys`,
// `cycleCount`).
// What moves here: every DECISION — the InfoNCE contrastive score (step 3),
// the EWC++ consolidation blend (step 4), duplicate suppression against
// existing tunnels + already-proposed keys (step 5), and the
// confidence-AND-attempts gate (step 6). The actor gathers inputs, calls
// `decide`, then writes ALPHA pairs to the dream sink or emits THETA
// proposals, and folds the returned consolidation back into its state.
//
// Splitting decision from I/O keeps the math conformance-gateable.

import Foundation

/// Pure dreaming-cycle decision logic used by `DreamingDaemon`. Identity-free
/// (`RowID` is its `String` alias); no substrate types appear in the signatures.
public enum DreamingDecision {

    /// InfoNCE softmax temperature for the contrastive score (step 3).
    /// `DreamingDaemon.temperature` forwards to this value.
    public static let temperature: Double = 0.2

    /// EWC++ retention factor (step 4). A consolidated confidence decays by
    /// at most this factor per barren cycle rather than being overwritten.
    /// `DreamingDaemon.ewcRetention` forwards to this value.
    public static let ewcRetention: Float = 0.9

    /// Decide one dreaming cycle over pre-gathered inputs (steps 3–6).
    ///
    /// - `observations`: latent candidates, in their incoming order
    ///   (preserved through `emitted` so emission order is deterministic).
    /// - `rewardByTarget`: per-target reward (used→1, unused→0), already
    ///   reduced by the actor from the recall traces.
    /// - `existingTunnelKeys`: candidate keys of drawer-to-drawer tunnels
    ///   the substrate already records (step 5 suppression).
    /// - `alreadyProposedKeys`: keys to suppress from prior proposals. THETA
    ///   supplies its persisted keys; ALPHA supplies an empty set.
    /// - `consolidated`: EWC++ consolidated confidence by key from prior
    ///   cycles.
    /// - `minConfidence` / `minAttempts` / `minSuccessRate`: policy gates.
    ///
    /// For each observation, in order: compute the contrastive score,
    /// blend with `consolidated[key] * ewcRetention` (keep the larger —
    /// step 4), record it; suppress if the key duplicates an existing
    /// tunnel or an already-proposed key; otherwise emit iff
    /// `effective >= minConfidence && attempts >= minAttempts`.
    public static func decide(
        observations: [Observation],
        rewardByTarget: [String: Float],
        existingTunnelKeys: Set<String>,
        alreadyProposedKeys: Set<String>,
        consolidated: [String: Float],
        minConfidence: Float,
        minAttempts: Int,
        minSuccessRate: Float
    ) -> Outcome {
        var emitted: [EmittedCandidate] = []
        var suppressedDuplicates = 0
        var belowThreshold = 0
        // Reserve up front: each grows by up to one entry per observation, and on
        // a high-traffic estate `observations` can be a large co-recall pair set
        // (bounded by the recalled set² within the drain window, not estate shape).
        // Without this, Swift's Dictionary/Set rehash-on-grow
        // (_copyOrMoveAndResize → String.hash) is a major cost on large co-recall sets.
        // reserveCapacity changes no results, only allocation behaviour.
        var scores: [String: Float] = [:]
        scores.reserveCapacity(observations.count)
        var updatedConsolidated = consolidated
        updatedConsolidated.reserveCapacity(consolidated.count + observations.count)
        // Track keys emitted this cycle so a duplicate pair within one
        // observation batch is emitted only once in either mode.
        var emittedKeysThisCycle: Set<String> = []
        emittedKeysThisCycle.reserveCapacity(observations.count)

        for obs in observations {
            let key = candidateKey(obs.endpointA, obs.endpointB)

            // Step 3 + 4: contrastive score, then EWC++ consolidation.
            let raw = contrastiveConfidence(
                evidenceTargets: obs.evidenceTargets,
                rewardByTarget: rewardByTarget,
                baseline: minSuccessRate)
            let retained = (updatedConsolidated[key] ?? 0) * ewcRetention
            let effective = Swift.max(raw, retained)
            updatedConsolidated[key] = effective
            scores[key] = effective

            // Step 5: suppress existing tunnels, supplied proposal keys,
            // and keys already emitted this cycle.
            if existingTunnelKeys.contains(key)
                || alreadyProposedKeys.contains(key)
                || emittedKeysThisCycle.contains(key) {
                suppressedDuplicates += 1
                continue
            }

            // Step 6: gate on confidence AND attempts.
            guard effective >= minConfidence, obs.attempts >= minAttempts else {
                belowThreshold += 1
                continue
            }
            emitted.append(EmittedCandidate(
                key: key,
                endpointA: obs.endpointA,
                endpointB: obs.endpointB,
                attempts: obs.attempts,
                confidence: effective))
            emittedKeysThisCycle.insert(key)
        }

        return Outcome(
            emitted: emitted,
            suppressedDuplicates: suppressedDuplicates,
            belowThreshold: belowThreshold,
            scores: scores,
            updatedConsolidated: updatedConsolidated)
    }
}
