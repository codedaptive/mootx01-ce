import Foundation

extension ProviderPreferenceStore {

    // MARK: Write

    /// Write a preference record atomically.
    ///
    /// Before writing, reads the current on-disk record to enforce the
    /// monotonic generation constraint: a write whose `preferenceGeneration`
    /// is ≤ the on-disk generation is refused with
    /// `DaemonProviderError.generationFault(.overflow)` (reusing the existing
    /// generation-fault vocabulary — "overflow" covers the "cannot advance"
    /// case; a dedicated case would require a wire-encoding change).
    ///
    /// The write does NOT require the provider lock.  The atomic rename +
    /// monotonic check is the conflict-detection mechanism.
    ///
    /// - Parameters:
    ///   - preference: The record to write.  Must carry a valid MAC (computed
    ///     by `ProviderPreference.signing(installationRoot:)` before calling
    ///     this method).
    /// - Throws: `DaemonProviderError.generationFault` when the proposed
    ///   generation is not a strict advance over the on-disk generation.
    ///   `DaemonProviderError.hygieneViolation` on any I/O failure.
    public func write(_ preference: ProviderPreference) throws {
        // Read the existing record to enforce the monotonic constraint.
        // If there is no existing record, generation 0 is the floor —
        // any positive generation is a valid first write.  We do not use
        // load() here because we need the raw generation before MAC
        // verification (a tampered record must still block generation
        // rollback even if its MAC is wrong).
        let onDiskGeneration = onDiskGenerationRaw()

        guard preference.preferenceGeneration > onDiskGeneration else {
            // Equal-or-lower generation: refuse.  This covers both a
            // duplicate write (same generation) and a rollback (lower).
            throw DaemonProviderError.generationFault(.overflow)
        }

        let data = preference.encoded()
        try SecureFiles.atomicReplace(data, at: fileURL)
    }

    // MARK: Private helpers

    /// Read the raw preference generation from disk without MAC verification.
    ///
    /// Used only by the write-side monotonic check.  Returns 0 for genuine
    /// absence, read failure, or unparseable generation — fail-safe: a
    /// corrupted generation defaults to 0, so a valid new write (generation ≥ 1)
    /// always advances past it.
    private func onDiskGenerationRaw() -> UInt64 {
        // We intentionally bypass SecureFiles.openValidatedIfExists here to
        // be resilient to marginal hygiene states that should not block a
        // legitimate preference write.  The MAC check (which does use the
        // hygiene path) is the security gate; this helper is only the
        // monotonic floor.
        guard let data = try? Data(contentsOf: fileURL),
              let record = ProviderPreference.decode(data)
        else { return 0 }
        return record.preferenceGeneration
    }
}
