import Foundation
import GeniusLocusKit
import LocusKit

// DrawerMapping.exportability(fromLabel:), the exportability adjective a frontmatter label names.
extension DrawerMapping {

    /// Inverse of `exportabilityLabel(_:)`. The match is exact, case-sensitive
    /// and untrimmed; any other label returns nil. Each caller applies its own
    /// policy to that nil:
    /// - palace import (`PalaceBridge.importExportability`) falls back to
    ///   `.public_`, since palace sources are already public. A `.secret`
    ///   sensitivity forces `.private_` before the label is read;
    /// - `JsonSeedFile.parseRecord` throws on an unrecognised label;
    /// - `VaultResidentService.importVaultToEstate` rejects the note when the
    ///   label is present, non-empty and unrecognised. It also rejects
    ///   `private`. An absent or empty label passes.
    static func exportability(fromLabel label: String) -> AdjectiveExportability? {
        switch label {
        case "private": return .private_
        case "public": return .public_
        default: return nil
        }
    }
}
