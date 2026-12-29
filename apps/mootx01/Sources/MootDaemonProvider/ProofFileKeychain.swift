import Foundation

/// A file-backed Keychain FAKE for the proof race: the "root" lives in a file
/// inside the proof context, so two racing shells share it while the real
/// data-protection Keychain is never touched (production darkness — the real
/// credential mint is licensed only by the production pipeline: production
/// lock layout and nil proof context; this fake carries no
/// ProductionCredentialAuthority marker, which is what keeps it usable here).
struct ProofFileKeychain: KeychainItemAuthority {
    let recorder: ProofCallRecorder
    let context: String
    /// The signed App Group spelling from the judged eligibility — the same
    /// identifier the provider resolves with.
    let appGroupIdentifier: String

    /// The fake item's location: inside the proof context, resolved through
    /// the SAME resolver-derived layout the provider uses — never argv.
    private func itemURL() -> URL? {
        guard let layout = try? ProviderRootLayout.resolve(
            resolver: AppGroupRootResolver(),
            groupIdentifier: appGroupIdentifier,
            proofContext: context
        ) else { return nil }
        return layout.providerDirectory.appendingPathComponent("proof-root.bin")
    }

    func copyItem(service: String, account: String, accessGroup: String) -> KeychainReadResult {
        recorder.record("keychain.copy")
        guard let url = itemURL() else { return .unavailable }
        guard let data = try? Data(contentsOf: url) else { return .notFound }
        return .found(Array(data))
    }

    func addItem(service: String, account: String, accessGroup: String, data: [UInt8]) -> KeychainWriteStatus {
        recorder.record("keychain.add")
        guard let url = itemURL() else { return .unavailable }
        if FileManager.default.fileExists(atPath: url.path) { return .duplicate }
        do {
            try Data(data).write(to: url, options: [.withoutOverwriting])
            return .added
        } catch {
            return FileManager.default.fileExists(atPath: url.path) ? .duplicate : .unavailable
        }
    }
}
