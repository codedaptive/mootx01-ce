import GeniusLocusKit

enum BasisRetrainPayLine {
    static func line(
        queued: Result<Bool, any Error>,
        pay: () async throws -> DutyDrainReport
    ) async -> String? {
        do {
            _ = try queued.get()
            return BasisRetrainOutcome.line(try await pay())
        } catch {
            return ClosedEstateLine.line(command: "drain", step: "basis retrain", error: error)
                ?? "mootx01 drain warning: basis retrain error: \(error) — continuing"
        }
    }
}
