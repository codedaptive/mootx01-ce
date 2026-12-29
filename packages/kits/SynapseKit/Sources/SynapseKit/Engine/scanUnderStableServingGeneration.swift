import Foundation

/// Run a paged scan so that its result belongs to one serving generation.
///
/// A paged scan reads several pages, so a publish flip (the serving
/// generation moving from `g` to `g+1`, then the superseded rows being
/// reclaimed) can land between two of them. `scan` is called with the
/// generation read before the scan; afterwards the generation is read again,
/// and when it moved the scan is repeated under the new one, up to
/// `maxAttempts` times. Returns nil when the generation kept moving for every
/// attempt, which the caller reports as an error rather than ranking a mix of
/// generations.
///
/// The function runs on the caller's actor (`isolation`), so a caller that is
/// an actor passes closures that touch its own state without crossing an
/// isolation boundary.
internal func scanUnderStableServingGeneration<T>(
    isolation: isolated (any Actor)? = #isolation,
    maxAttempts: Int,
    currentGeneration: () async throws -> Int64,
    scan: (Int64) async throws -> T
) async throws -> (generation: Int64, result: T)? {
    for _ in 0..<max(maxAttempts, 0) {
        let generation = try await currentGeneration()
        let result = try await scan(generation)
        if try await currentGeneration() == generation {
            return (generation: generation, result: result)
        }
    }
    return nil
}
