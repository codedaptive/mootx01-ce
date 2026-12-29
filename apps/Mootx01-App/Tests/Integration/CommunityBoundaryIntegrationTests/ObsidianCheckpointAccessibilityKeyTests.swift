import Foundation
import Testing

// MARK: - Checkpoint accessibility key (R-C23)

@Suite("Obsidian checkpoint accessibility key (R-C23)")
struct ObsidianCheckpointAccessibilityKey {

    @Test("the checkpoint a11y key resolves in the shipped table, so VoiceOver never hears the raw dotted key")
    func checkpointAccessibilityKeyResolves() throws {
        let table = try communityLocalizationTable()
        let key = "obsidian.status.checkpoint.a11y %lld"
        let value = try #require(table[key], "Missing localization key: \(key)")
        #expect(value.contains(" "))
        #expect(value != key)
    }
}
