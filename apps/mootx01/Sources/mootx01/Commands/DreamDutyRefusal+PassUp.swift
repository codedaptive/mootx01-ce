// DreamDutyRefusal+PassUp.swift

#if os(macOS)
import GeniusLocusKit

extension DreamDutyRefusal {
    /// Runs `body`, throwing `DreamDutyRefusal(duty:)` when the HLC refuses its stamp; any other error is rethrown unchanged.
    static func passUp(_ duty: DutyKind, _ body: () async throws -> Void) async throws {
        do {
            try await body()
        } catch GeniusLocusKitError.counterExhausted {
            throw DreamDutyRefusal(duty: duty)
        }
    }
}
#endif
