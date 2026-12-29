import Foundation
import MootInstallerCore

extension UninstallCommand {
    static func removeInstallTree(
        _ tree: URL?,
        warn: (String) -> Void = { FileHandle.standardError.write(Data(($0 + "\n").utf8)) }
    ) -> String {
        guard let tree else {
            return "  ⓘ Found no absolute home directory; no install tree was removed."
        }
        do {
            for left in try Installer.removePlacedBinary(installTree: tree) {
                warn("warning: left \(left.path): a directory, not a launcher mootx01 placed")
            }
            return "  ✓ Removed placed binaries and PATH entries."
        } catch {
            return "  ✗ Could not remove placed binary: \(error)"
        }
    }
}
