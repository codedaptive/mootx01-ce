// NeuronKit+LearnedPreference.swift
//
// The learned half of the preference lenses (SPEC § 7.3, Lens 4), beside `NeuronKit.representationBias` (Bias.swift).

import Foundation

extension NeuronKit {
    /// The reserved name for the shared neutral baseline competitor in the
    /// anchor reduction. A curation record literally named this collides with
    /// the synthetic baseline and surfaces as `MOOTx01Error.selfPairing`.
    public static let preferenceBaselineSentinel = "PREFERENCE_BASELINE"

    public static let maxPreferenceRooms = 200

    /// Fit a Bradley-Terry preference over rooms from per-room curation records
    /// `(label, endorsements, dismissals)`, re-centred on a neutral baseline and
    /// returned strongest first (ties by ascending label). Labels must be
    /// unique. Empty input ⇒ empty output.
    ///
    /// The anchor reduction: every room competes against one shared neutral
    /// baseline, beating it once per endorsement and losing once per dismissal,
    /// with a uniform +1 pseudo-win added in EACH direction between every room
    /// and the baseline. That minimal symmetric prior makes the directed win
    /// graph strongly connected — so the fit is finite even for a one-sided room
    /// and `disconnectedComparisonGraph` cannot arise — and shrinks
    /// little-curated rooms toward the baseline. The baseline's fitted strength
    /// is subtracted from every room so the baseline reads exactly 0.
    ///
    /// - Parameter now: Caller timestamp forwarded to the fitter's telemetry.
    /// - Throws: `MOOTx01Error.selfPairing` only if a room is literally named
    ///   the baseline sentinel.
    public static func learnedPreference(records: [(label: String, endorsements: Int,
                                                    dismissals: Int)], now: Date) throws -> [PreferenceStrength] {
        guard !records.isEmpty else { return [] }
        // Bound the dense fitter: reject an over-large competitor set rather
        // than allocate O(n²) matrices and run O(n²) sweeps over it (DoS guard).
        guard records.count <= maxPreferenceRooms else {
            throw MOOTx01Error.tooManyCompetitors(count: records.count)
        }

        let baseline = preferenceBaselineSentinel

        // Build the anchor-reduction tally. Each room vs the baseline:
        //   +1 pseudo-win each direction (the symmetric prior),
        //   +endorsements room-beats-baseline, +dismissals baseline-beats-room.
        //
        // Guard: clamp endorsements and dismissals to ≥ 0 before adding the +1
        // prior. Curation counts are stored as Int and should always be
        // non-negative, but corrupted records or misrouted callbacks could
        // produce negative values. A negative + 1 still yields a negative
        // PairwiseOutcome.count, which contributes no tally weight (per
        // PairwiseOutcome spec) while still adding the competitor to the
        // connected-graph check — silently defeating the neutral prior and
        // potentially producing infinite or NaN Bradley-Terry scores. Clamping
        // to max(0, x) ensures the minimum effective count is always 1 (the
        // prior alone), so every room has at least one win and one loss against
        // the baseline regardless of the incoming data quality.
        var outcomes: [PairwiseOutcome] = []
        for record in records {
            // A room named the baseline would pair with itself in the tally;
            // surface it rather than silently merge (§ 6).
            if record.label == baseline {
                throw MOOTx01Error.selfPairing(competitor: baseline)
            }
            let wins: Int = max(0, record.endorsements) + 1
            let losses: Int = max(0, record.dismissals) + 1
            outcomes.append(PairwiseOutcome(winner: record.label, loser: baseline, count: wins))
            outcomes.append(PairwiseOutcome(winner: baseline, loser: record.label, count: losses))
        }

        // Surface the gated fitter (I-17): it does the MM iteration, gauge-fix,
        // and CI bounds.
        let fitted: [BradleyTerryScore] = try bradleyTerry(outcomes: outcomes, now: now)

        // Re-centre on the baseline's fitted strength so the baseline reads 0
        // and each room's sign is its preference relative to neutral.
        let baselineScore: BradleyTerryScore? = fitted.first { (score: BradleyTerryScore) -> Bool in
            score.competitorID == baseline
        }
        let baselineStrength: Double = baselineScore?.strength ?? 0
        // Aggregate duplicate labels by summing their counts. The Bradley-Terry
        // fitter already treats repeated records of one label as a single
        // competitor (identity is the label), so the per-label display counts
        // are the totals across those records. Plain Dictionary(uniqueKeysWithValues:)
        // would instead TRAP the process on a duplicate label. Summing matches
        // the fitter's own competitor aggregation.
        let pairs: [(String, (Int, Int))] = records.map {
            (record: (label: String, endorsements: Int, dismissals: Int)) -> (String, (Int, Int)) in
            (record.label, (record.endorsements, record.dismissals))
        }
        let countsByLabel: [String: (Int, Int)] = Dictionary(
            pairs,
            uniquingKeysWith: { (lhs: (Int, Int), rhs: (Int, Int)) -> (Int, Int) in
                (lhs.0 + rhs.0, lhs.1 + rhs.1)
            })

        let rooms: [PreferenceStrength] = fitted.compactMap { (score: BradleyTerryScore) -> PreferenceStrength? in
            guard score.competitorID != baseline else { return nil }
            let counts: (Int, Int) = countsByLabel[score.competitorID] ?? (0, 0)
            return PreferenceStrength(
                label: score.competitorID,
                strength: score.strength - baselineStrength,
                confidenceLow: score.confidenceLow - baselineStrength,
                confidenceHigh: score.confidenceHigh - baselineStrength,
                endorsements: counts.0,
                dismissals: counts.1)
        }
        return rooms.sorted { (lhs: PreferenceStrength, rhs: PreferenceStrength) -> Bool in
            lhs.strength == rhs.strength ? lhs.label < rhs.label : lhs.strength > rhs.strength
        }
    }
}
