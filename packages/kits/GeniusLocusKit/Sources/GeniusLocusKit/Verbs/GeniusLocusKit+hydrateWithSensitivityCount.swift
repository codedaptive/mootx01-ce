import LocusKit

extension GeniusLocusKit {
    /// Hydrate the caller's exact candidate IDs through LocusKit's counted gate.
    public func hydrateWithSensitivityCount(
        _ handle: EstateHandle, ids: [String], frame: RecallFrame,
        hydrationLevel: HydrationLevel
    ) async throws -> GLKHydrationResult {
        let result = try await estate(for: handle).hydrateWithSensitivityCount(
            ids: ids, matchingFrame: frame, hydrationLevel: hydrationLevel)
        return GLKHydrationResult(drawers: result.rows, withheldBySensitivity: result.withheldBySensitivity)
    }
}
