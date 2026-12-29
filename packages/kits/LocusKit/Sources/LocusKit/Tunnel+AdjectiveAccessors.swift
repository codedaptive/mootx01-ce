import Foundation
import SubstrateKernel

// MARK: - Adjective bitmap accessors

public extension Tunnel {

    /// Exportability is independent of the sensitivity ceiling.
    var exportability: AdjectiveExportability {
        AdjectiveExportability(rawValue: Int(BitField.extractField(adjectiveBitmap, shift: 12, width: 6))) ?? .private_
    }

    /// Decode bits 6–11 of `adjectiveBitmap` as an `AdjectiveSensitivity`.
    ///
    /// Returns `.secret` for an undeclared raw value, the same fallback as
    /// `KGFact.adjectiveSensitivity` and `Drawer.adjectiveSensitivity`. Named
    /// `adjectiveSensitivity` (not `sensitivity`) to avoid colliding with the
    /// provenance-bitmap `sensitivity` accessor. Cookbook §2.3 6-bit field.
    var adjectiveSensitivity: AdjectiveSensitivity {
        // Cookbook §2.3: sensitivity at bits 6–11 of adjectiveBitmap.
        AdjectiveSensitivity(rawValue: Int(BitField.extractField(adjectiveBitmap, shift: 6, width: 6))) ?? .secret
    }
}
