import Foundation

public extension Drawer {
    /// Whether this drawer matches the vault-import rule
    /// (`VaultImportRule.matches`), whatever its bit 30 says.
    var matchesVaultImportRule: Bool {
        VaultImportRule.matches(operationalBitmap: operationalBitmap, addedBy: addedBy)
    }

    /// Whether this drawer is vault-sourced: bit 30 or the vault-import rule
    /// (`VaultImportRule.isVaultSourced`).
    var isVaultSourced: Bool {
        VaultImportRule.isVaultSourced(operationalBitmap: operationalBitmap, addedBy: addedBy)
    }
}
