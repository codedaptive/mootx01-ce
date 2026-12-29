import Foundation

extension HarnessMemorySettings {

    static func backupIfPresent(settingsURL: URL, now: Date) throws {
        _ = try BackupBeside.copy(settingsURL, marker: "mootx01-bak", now: now)
    }

    public static func readSettingsStrict(at settingsURL: URL) throws -> [String: Any] {
        guard FileManager.default.fileExists(atPath: settingsURL.path) else { return [:] }
        let data = try Data(contentsOf: settingsURL).strippingLeadingUTF8BOM
        let parsed: Any
        do {
            parsed = try JSONSerialization.jsonObject(with: data, options: .fragmentsAllowed)
        } catch {
            let detail = (error as NSError).userInfo[NSDebugDescriptionErrorKey] as? String
            throw HarnessMemorySettingsParseError(detail: detail ?? error.localizedDescription)
        }
        return parsed as? [String: Any] ?? [:]
    }

    static func writeSettings(_ root: [String: Any], to settingsURL: URL) throws {
        let dir = settingsURL.deletingLastPathComponent()
        try FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let data = try JSONSerialization.data(
            withJSONObject: root,
            options: [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]
        )
        try data.write(to: settingsURL, options: .atomic)
    }
}
