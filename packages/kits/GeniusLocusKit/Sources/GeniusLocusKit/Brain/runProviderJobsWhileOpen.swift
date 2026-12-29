import Foundation

func runProviderJobsWhileOpen(
    isolation: isolated (any Actor)? = #isolation,
    estateUUID: UUID, isOpen: () -> Bool, runJob: () async throws -> Bool
) async throws -> Int {
    var ran = 0
    while true {
        guard isOpen() else { throw GeniusLocusKitError.estateNotOpen(estateUUID: estateUUID) }
        guard try await runJob() else { return ran }
        ran += 1
    }
}
