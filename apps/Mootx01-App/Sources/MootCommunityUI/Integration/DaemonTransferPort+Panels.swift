import Foundation
import MootCommunityGateway
#if os(macOS)
import AppKit
#endif

#if os(macOS)
extension DaemonTransferPort {
    static func runImportPanel() async -> URL? {
        await MainActor.run {
            let panel = NSOpenPanel()
            panel.canChooseFiles = true
            panel.canChooseDirectories = true
            panel.allowsMultipleSelection = false
            return panel.runModal() == .OK ? panel.url : nil
        }
    }

    static func runExportPanel() async -> URL? {
        await MainActor.run {
            let panel = NSSavePanel()
            panel.nameFieldStringValue = "MOOTx01 Export"
            panel.canCreateDirectories = true
            // Start in a known folder: the guard refuses every name while the panel has no directory.
            panel.directoryURL = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask).first
            // The panel holds its delegate weakly; the guard lives until runModal returns.
            let nameGuard = ExportPanelNameGuard()
            panel.delegate = nameGuard
            return withExtendedLifetime(nameGuard) { panel.runModal() == .OK ? panel.url : nil }
        }
    }
}
#endif
