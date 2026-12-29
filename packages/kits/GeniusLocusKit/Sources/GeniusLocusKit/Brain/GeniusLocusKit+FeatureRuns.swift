// Whether a preferred-worker task's work may run, with fact extraction
// decided by `factExtractionPermitted(for:)`.

extension GeniusLocusKit {

    /// Whether `taskID`'s work may run: the fact-extraction gate for
    /// `FactDerivationAdapter.taskID`, the task's feature preference for every
    /// other task.
    func featureRuns(taskID: String, for handle: EstateHandle) async throws -> Bool {
        guard taskID != FactDerivationAdapter.taskID else { return try await factExtractionPermitted(for: handle) }
        return try await featurePreference(taskID: taskID, for: handle).enabled
    }
}
