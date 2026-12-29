// Preference lenses (SPEC § 7.3, Lens 4). Two halves of "what the estate leans
// toward / away from": representationBias is the DISTRIBUTIONAL half (a signed
// share difference, honest about being exactly that); learnedPreference is the
// LEARNED half (a Bradley-Terry utility fitted from curation choices via the
// anchor reduction). Computation is pure over its inputs (I-18); optional
// fitter telemetry uses the caller's timestamp. learnedPreference surfaces
// NeuronKit's gated `bradleyTerry` fitter — it owns no fitting math
// (I-17), only the anchor construction and baseline re-centring.

import Foundation

extension NeuronKit {
    /// Signed representation bias of `estate` against `reference`, per category
    /// over the UNION of both label sets. Each side's mass is normalised to a
    /// share; a category present only in the reference gets estate share 0
    /// (strongly negative = avoided). Sorted by bias descending — most
    /// over-represented first, most avoided last, ties by ascending label.
    /// Both empty ⇒ empty (C-16).
    public static func representationBias(estate: [(label: String, mass: Double)],
                                          reference: [(label: String, mass: Double)]) -> [CategoryBias] {
        let estateShareByLabel = shares(of: estate)
        let referenceShareByLabel = shares(of: reference)

        var labels = Set(estateShareByLabel.keys)
        labels.formUnion(referenceShareByLabel.keys)
        guard !labels.isEmpty else { return [] }

        let result = labels.map { label -> CategoryBias in
            let e = estateShareByLabel[label] ?? 0
            let r = referenceShareByLabel[label] ?? 0
            return CategoryBias(label: label, estateShare: e, referenceShare: r, bias: e - r)
        }
        return result.sorted { lhs, rhs in
            lhs.bias == rhs.bias ? lhs.label < rhs.label : lhs.bias > rhs.bias
        }
    }

    /// Normalise `(label, mass)` pairs to shares summing to 1 (a side with no
    /// mass yields an empty map ⇒ all shares 0). Internal shaping helper.
    private static func shares(of items: [(label: String, mass: Double)]) -> [String: Double] {
        let total = items.reduce(0) { $0 + $1.mass }
        guard total > 0 else { return [:] }
        var out = [String: Double](minimumCapacity: items.count)
        for item in items { out[item.label, default: 0] += item.mass / total }
        return out
    }
}
