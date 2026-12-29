import Foundation
import GeniusLocusKit
import LocusKit

// DrawerMapping.sensitivity(fromLabel:), the sensitivity tier a frontmatter label names.
extension DrawerMapping {

    /// Inverse of `sensitivityLabel(_:)`. The match is exact, case-sensitive
    /// and untrimmed; any other label returns nil. Each caller applies its own
    /// policy to that nil:
    /// - `makeCaptureFrame`, behind `buildNoteFrame` and `importNote`, falls
    ///   back to `.normal`;
    /// - palace import (`PalaceBridge.buildChromaFrame`) falls back to `.normal`;
    /// - `JsonSeedFile.parseRecord` throws on an unrecognised label;
    /// - `VaultResidentService.importVaultToEstate` rejects the note when the
    ///   label is present, non-empty and unrecognised. It also rejects
    ///   `restricted` and `secret`. An absent or empty label passes.
    static func sensitivity(fromLabel label: String) -> AdjectiveSensitivity? {
        switch label {
        case "normal": return .normal
        case "elevated": return .elevated
        case "restricted": return .restricted
        case "secret": return .secret
        default: return nil
        }
    }
}
