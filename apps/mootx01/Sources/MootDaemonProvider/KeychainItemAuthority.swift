/// Reads and writes exactly one Keychain item shape — the installation root.
/// Injected so tests can drive every fault class without entitlements, and so
/// proof modes can substitute a journaling fake instead of ever touching the
/// production data-protection Keychain.
public protocol KeychainItemAuthority: Sendable {
    /// Read the item.
    func copyItem(service: String, account: String, accessGroup: String) -> KeychainReadResult
    /// Add the item. Only `InstallationRootAuthority` may call this, and only
    /// while holding the provider lock.
    func addItem(service: String, account: String, accessGroup: String, data: [UInt8]) -> KeychainWriteStatus
}
