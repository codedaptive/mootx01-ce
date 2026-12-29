import GeniusLocusKit

extension AriaMCPMain {
    /// Report declared-plaintext creation through `warn` for `.newPlaintextDeclared`;
    /// other postures emit nothing. `run()` calls this only for registered SQLite
    /// opens, passing the estate's manifest path and `Logging.stderr.log`, before
    /// the separate encryption-pending check.
    static func reportPlaintextCreation(
        _ posture: EstateOpenPosture.Posture,
        manifestPath: String,
        warn: (String) -> Void
    ) {
        guard posture == .newPlaintextDeclared else { return }
        warn("ARIA_MCP: creating estate UNENCRYPTED — its manifest \(manifestPath) declares plaintext. Run `mootx01 upgrade` to encrypt.")
    }
}
