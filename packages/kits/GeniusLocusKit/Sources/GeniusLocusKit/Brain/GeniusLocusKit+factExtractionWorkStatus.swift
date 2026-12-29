import Foundation

extension GeniusLocusKit {
    public func factExtractionWorkStatus(_ handle: EstateHandle, now: Date) async throws -> FactExtractionWorkStatus {
        try await factExtractionWorkStatus(handle, now: now, until: { true }) ?? FactExtractionWorkStatus()
    }
}
