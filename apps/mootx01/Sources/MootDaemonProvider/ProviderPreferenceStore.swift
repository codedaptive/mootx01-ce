import Foundation

// MARK: - ProviderPreferenceStore

/// Durable preference store.
///
/// Writes atomically via `SecureFiles.atomicReplace`.  Reads fail-closed on
/// any error (unreadable, malformed, MAC-invalid, rollback) — the store never
/// returns a permissive default.  The write path does NOT require the provider
/// lock; conflict detection is via monotonic generation + MAC + atomic rename.
///
/// The store is intentionally stateless between reads/writes — it has no
/// in-memory cache of the last-seen generation.  The arbiter's monotonic
/// check is the guard against rollback on read.  The write-side monotonic
/// check is enforced by reading the current record before every write and
/// refusing if the on-disk generation is ≥ the proposed generation.
public struct ProviderPreferenceStore: Sendable {

    /// The URL of the preference file.  Must be `ProviderRootLayout.preferenceFile`
    /// (in `supportDirectory`, beside the descriptor, NOT inside `providerDirectory`).
    public let fileURL: URL

    /// The K_install bytes used for MAC derivation.  Never stored to disk.
    public let installationRoot: [UInt8]

    public init(fileURL: URL, installationRoot: [UInt8]) {
        self.fileURL = fileURL
        self.installationRoot = installationRoot
    }

    // MARK: Read

    /// Load and MAC-verify the on-disk preference.
    ///
    /// Returns `.none` for genuine absence, read failure, malformed JSON, or
    /// MAC failure — every non-success path is `.none`, never a permissive
    /// default.  Returns `.invalid` for records that decode but fail MAC
    /// verification, so callers can distinguish "no record" from "tampered
    /// record" for diagnostics — neither is trusted.
    ///
    /// Rollback detection:  if `minimumExpectedGeneration` is provided and the
    /// on-disk record's generation is strictly less than it, the record is
    /// refused as a rollback and `.invalid` is returned.
    public func load(
        minimumExpectedGeneration: UInt64 = 0
    ) -> ProviderPreferenceObservation {
        // Open and read the file.  ENOENT is genuine absence (.none); any
        // other failure is also .none (fail-closed — an unreadable record is
        // not a permissive grant).
        //
        // openValidatedIfExists returns Int32? (nil for genuine ENOENT) and
        // throws for all other failures.  try? flattens throws→Optional, so
        // the result is Int32?? — the outer layer covers the throw path, the
        // inner covers ENOENT.  Flatten via flatMap before guard-letting so
        // both absence paths (ENOENT → .none(inner), throw → .none(outer))
        // resolve to .none correctly.
        let fdOpt: Int32? = (try? SecureFiles.openValidatedIfExists(fileURL, flags: O_RDONLY)).flatMap { $0 }
        guard let descriptor = fdOpt else {
            return .none
        }
        defer { close(descriptor) }

        guard let bytes = try? SecureFiles.readAll(fd: descriptor) else {
            return .none
        }
        let data = Data(bytes)

        // Decode structure — wrong key set or wrong types → nil → .none.
        guard let record = ProviderPreference.decode(data) else {
            return .none
        }

        // Rollback detection: refuse a generation that retreated from what
        // we last confirmed.  A lower generation on disk than expected is a
        // rollback (crash after rename, or active tampering); treated as
        // .invalid so the caller can surface a diagnostic.
        guard record.preferenceGeneration >= minimumExpectedGeneration else {
            return .invalid
        }

        // MAC verification — constant-time, fail-closed.  A wrong-domain or
        // wrong-key MAC is indistinguishable from a tampered record here
        // (by design: we do not reveal which check failed).
        guard record.verifyMAC(installationRoot: installationRoot) else {
            return .invalid
        }

        return .verified(
            preferredKind: record.preferredKind,
            preferenceGeneration: record.preferenceGeneration
        )
    }
}
