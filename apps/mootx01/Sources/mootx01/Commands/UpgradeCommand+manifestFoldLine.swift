import GeniusLocusKitSchemaMigrations

extension UpgradeCommand {
    static func manifestFoldLine(_ folded: ManifestPreferenceFold.Report) -> String {
        folded.found.isEmpty
            ? "  ✓ preference table: nothing to move from the estate manifest"
            : "  ✓ preference table: \(folded.copied.count) of \(folded.found.count) estate manifest setting(s) copied, all \(folded.found.count) removed from the manifest (\(folded.found.joined(separator: ", ")))"
    }
}
