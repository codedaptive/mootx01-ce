#if os(macOS)
import AppKit
import MootProductIdentity

/// Save-panel delegate meant to make the export panel turn away a name already
/// present in the chosen folder instead of offering to replace it.
///
/// NSSavePanel.h says `panel(_:userEnteredFilename:confirmed:)` is sent before
/// the extension is appended, and before the user is potentially asked to
/// replace a file. The guard returns nil to turn a name away; the header does
/// not document what the panel does after a nil return, and that is unverified
/// until it is checked on macOS. A typed name is resolved against the folder,
/// so a subfolder or absolute path is checked where it points. When the user
/// confirmed an existing name (`okFlag`), a short sheet on the panel says why,
/// and they pick another name. With no folder known, or a name that is ~ or
/// starts with ~/, the name returns nil and no sheet is shown.
@MainActor
final class ExportPanelNameGuard: NSObject, NSOpenSavePanelDelegate {

    private let entryExists: (URL) -> Bool

    /// The default looks at the entry itself without following a final
    /// symlink (`attributesOfItem` does not traverse it): a dangling link is
    /// still an entry, so the name counts as taken; the header does not say
    /// whether AppKit then offers to replace it.
    init(entryExists: @escaping (URL) -> Bool = { (try? FileManager.default.attributesOfItem(atPath: $0.path)) != nil }) {
        self.entryExists = entryExists
    }

    /// The name to accept, or nil when `filename`, resolved against
    /// `directory`, already exists. With no directory known, or a name that
    /// is ~ or starts with ~/ (which `URL(fileURLWithPath:relativeTo:)` does
    /// not expand), the name cannot be checked, so it is refused without asking.
    func acceptedFilename(_ filename: String, in directory: URL?) -> String? {
        guard let directory, !Self.isHomePath(filename) else { return nil }
        return entryExists(URL(fileURLWithPath: filename, relativeTo: directory)) ? nil : filename
    }

    private static func isHomePath(_ filename: String) -> Bool {
        filename == "~" || MootProductIdentity.hasUnicodeScalarPrefix(filename, "~/")
    }

    func panel(_ sender: Any, userEnteredFilename filename: String, confirmed okFlag: Bool) -> String? {
        let panel = sender as? NSSavePanel
        guard let directory = panel?.directoryURL, !Self.isHomePath(filename) else { return nil }
        if let accepted = acceptedFilename(filename, in: directory) { return accepted }
        // The sentence says the name is taken, so it is shown only for a name
        // checked in a known folder.
        if okFlag, let panel {
            let alert = NSAlert()
            alert.messageText = CommunityDaemonReason(code: "destination-exists").explanation
            alert.beginSheetModal(for: panel)
        }
        return nil
    }
}
#endif
