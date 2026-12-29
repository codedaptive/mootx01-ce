// The one place GeniusLocusKit decides whether fact-extraction work runs or
// is owed: `factExtractionPermitted(for:)`. Every reader that prepares,
// counts or reports fact-extraction work asks it. Off by default (ADR 0224):
// only the estate's `feature_preference.fact-extraction` row opens it.

extension GeniusLocusKit {

    /// Whether fact extraction may run on this estate: true only when the
    /// estate's `feature_preference.fact-extraction` row is enabled. An absent
    /// row keeps the gate shut, and a stored `fact_extraction` `"on"` never
    /// opens it, because this gate does not read that key.
    func factExtractionPermitted(for handle: EstateHandle) async throws -> Bool {
        try await featurePreference(taskID: FactDerivationAdapter.taskID, for: handle).enabled
    }
}
