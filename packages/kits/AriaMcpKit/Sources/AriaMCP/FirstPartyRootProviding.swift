// FirstPartyRootProviding.swift

/// Supplies the 32-byte installation root.
///
/// An interface rather than a concrete reader so tests can inject a fixed root
/// and specific failures without a Keychain, and so the real provider can sit
/// behind the exclusive lock without touching this file. Internal to AriaMCP:
/// code outside the module builds a server through the two entries in
/// `FirstPartyAuthServer+Entries.swift`.
protocol FirstPartyRootProviding: Sendable {

    /// The installation root, exactly `rootKeyByteCount` bytes.
    ///
    /// - Throws: `FirstPartyAuthError` on every failure. There is no "absent"
    ///   success case.
    func installationRoot() async throws -> [UInt8]

    /// Monotonic; bumped by an explicit rotation. A change revokes every
    /// session derived under the previous value.
    var credentialGeneration: UInt64 { get }
}
