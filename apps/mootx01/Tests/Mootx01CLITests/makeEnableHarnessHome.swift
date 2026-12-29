import Foundation
import MootInstallerCore

func makeEnableHarnessHome(withSettings: Bool = true) throws -> URL {
    let home = FileManager.default.temporaryDirectory
        .appendingPathComponent("enable-harness-\(UUID().uuidString)", isDirectory: true)
    let settingsURL = MootPaths.globalClaudeSettingsURL(homeDirectory: home)
    try FileManager.default.createDirectory(at: settingsURL.deletingLastPathComponent(), withIntermediateDirectories: true)
    if withSettings {
        try Data(#"{"theme":"dark"}"#.utf8).write(to: settingsURL)
    }
    return home
}
