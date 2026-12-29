import Foundation

/// A fresh vault path under `base`, not yet created. Callers pass their own
/// target's `ScratchDirectory.active`, so the vault is removed with the test's
/// scratch directory.
package func makeVaultScratchDir(in base: URL) -> URL {
    base
        .appendingPathComponent("vaulttools-\(UUID().uuidString)", isDirectory: true)
}
