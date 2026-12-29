import Foundation

extension MootProductIdentity.Settings {
    static func encodeAndReplace(_ root: [String: Any], atResolvedPath target: String) throws {
        guard let written = try? JSONSerialization.data(withJSONObject: root,
                                                        options: [.prettyPrinted, .sortedKeys, .withoutEscapingSlashes]) else {
            throw WriteError("config.json could not be encoded")
        }
        do {
            try replaceAtomically(written, atResolvedPath: target)
        } catch {
            throw WriteError("config.json could not be written: \(error.localizedDescription)")
        }
    }
}
