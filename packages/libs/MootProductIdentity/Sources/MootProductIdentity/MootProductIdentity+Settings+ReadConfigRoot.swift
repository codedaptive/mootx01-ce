import Foundation

extension MootProductIdentity.Settings {
    static func readConfigRoot(in configurationDirectory: URL) throws -> (target: String, root: [String: Any]?) {
        let target: String
        do {
            target = try resolvedConfigPath(in: configurationDirectory)
        } catch {
            throw WriteError("config.json could not be written: \(error.localizedDescription)")
        }
        guard FileManager.default.fileExists(atPath: target) else { return (target, nil) }
        guard let data = try? Data(contentsOf: URL(fileURLWithPath: target)), ConfigJSONText.readable(data) else {
            throw WriteError("config.json is unreadable")
        }
        guard let root = try? JSONSerialization.jsonObject(with: data) as? [String: Any] else {
            throw WriteError("config.json is not a JSON object")
        }
        return (target, root)
    }
}
