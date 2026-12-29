import Foundation

extension ObsidianAdapter {
    /// Map each note name to its first stable source key in the supplied order.
    /// Export rendering and resident baseline recording share this link resolution.
    static func keyByName(for notes: [NoteIR]) -> [String: String] {
        var keys: [String: String] = [:]
        for note in notes {
            let name = (note.stableSourceKey as NSString).lastPathComponent
            if keys[name] == nil {
                keys[name] = note.stableSourceKey
            }
        }
        return keys
    }
}
