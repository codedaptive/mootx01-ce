// The test-only switch that lets fact extraction run on a kit.

import Foundation

extension GeniusLocusKit {

    /// The test-only seam: turns the estate's fact extraction on through
    /// `setFactExtractionEnabled`, which the fact-extraction gate
    /// (`factExtractionPermitted(for:)`) reads, so the gate opens on this
    /// estate. The shipped build never calls it.
    @_spi(Testing)
    public func permitFactExtractionForTesting(for handle: EstateHandle, now: Date) async throws {
        try await setFactExtractionEnabled(true, for: handle, now: now)
    }
}
