import Foundation

extension CorpusContentEngine {
    func settleOwed(at owedAt: Date) async throws -> Bool {
        if try await settleYoungBasisIfGrown(now: owedAt, requireIdleInFlight: true) { return true }
        return try await youngGrownModelIDs().isEmpty
    }
}
