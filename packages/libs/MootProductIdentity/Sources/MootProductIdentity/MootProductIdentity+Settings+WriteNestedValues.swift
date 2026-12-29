import Foundation

extension MootProductIdentity.Settings {
    public static func writeNestedValues(
        _ values: [(path: [String], value: String)],
        configurationDirectory: URL = MootProductIdentity.Storage.configurationDirectory
    ) throws {
        let (target, existing) = try readConfigRoot(in: configurationDirectory)
        let root = try settingNestedValues(values, in: existing ?? [:])
        do {
            try FileManager.default.createDirectory(at: configurationDirectory, withIntermediateDirectories: true)
        } catch {
            throw WriteError("config.json could not be written: \(error.localizedDescription)")
        }
        try encodeAndReplace(root, atResolvedPath: target)
    }
}
