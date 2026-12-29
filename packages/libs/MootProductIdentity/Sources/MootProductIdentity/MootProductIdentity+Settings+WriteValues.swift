import Foundation

extension MootProductIdentity.Settings {
    public static func writeValues<Value: SettingValueConvertible>(
        _ values: [String: Value],
        inSection section: String,
        configurationDirectory: URL = MootProductIdentity.Storage.configurationDirectory
    ) throws {
        let (target, existing) = try readConfigRoot(in: configurationDirectory)
        var root = existing ?? [:]
        var object: [String: Any] = [:]
        if let current = root[section] {
            guard let parsed = current as? [String: Any] else { throw WriteError("config.json \(section) is not a JSON object") }
            object = parsed
        }
        object.merge(values.mapValues { $0.settingValue.jsonObject }) { _, new in new }
        root[section] = object
        do {
            try FileManager.default.createDirectory(at: configurationDirectory, withIntermediateDirectories: true)
        } catch {
            throw WriteError("config.json could not be written: \(error.localizedDescription)")
        }
        try encodeAndReplace(root, atResolvedPath: target)
    }
}
