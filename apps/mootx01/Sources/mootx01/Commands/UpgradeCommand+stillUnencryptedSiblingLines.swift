// UpgradeCommand+stillUnencryptedSiblingLines.swift
//
// The `Also STILL UNENCRYPTED` lines the encryption migration prints for
// sidelined `-wal` and `-shm` siblings (macOS only).

import Foundation
import MootInstallerCore

#if os(macOS)
extension UpgradeCommand {
    /// The `Also STILL UNENCRYPTED` lines for the swap's sidelined `-wal` and
    /// `-shm` siblings, one per sibling, in the order the swap reported them.
    ///
    /// Each line names the sibling's untrashed path when the trash seam left the
    /// file in place, and its trashed location when the seam moved it. A sibling
    /// with neither path set has nowhere to point, so it yields no line. The
    /// Rust port's `still_unencrypted_sibling_lines` renders the same text.
    static func stillUnencryptedSiblingLines(
        _ siblings: [EstateEncryptionMigrator.SiblingOutcome]
    ) -> [String] {
        siblings.compactMap { sibling -> String? in
            guard let path = sibling.untrashedPath ?? sibling.trashedURL?.path else {
                return nil
            }
            return "    Also STILL UNENCRYPTED: \(path)"
        }
    }
}
#endif
