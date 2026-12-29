/// The installation root with its provenance.
public struct InstallationRoot: Sendable, Equatable {

    /// How the root came to exist in this activation.
    public enum Provenance: String, Sendable, Equatable {
        /// Found in the Keychain; an ordinary activation, reinstall, or
        /// upgrade reuses it.
        case existing
        /// Freshly minted by this activation — first run on this install.
        case minted
    }

    /// Exactly `FirstPartyAuthProtocol.rootKeyByteCount` bytes.
    public let bytes: [UInt8]
    /// Whether this activation found or minted the root.
    public let provenance: Provenance

    public init(bytes: [UInt8], provenance: Provenance) {
        self.bytes = bytes
        self.provenance = provenance
    }
}
