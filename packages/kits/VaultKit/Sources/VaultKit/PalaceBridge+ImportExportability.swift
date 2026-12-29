import LocusKit

// PalaceBridge.importExportability, the exportability adjective for imported palace content.
extension PalaceBridge {

    // MARK: - Exportability derivation

    /// Exportability adjective for imported palace content. Palace/markdown
    /// sources are already-public material, so the policy default is `.public_`
    /// (a `.private_` default would wrongly wall off content that was never
    /// protected). A frontmatter `exportability:` label overrides the default.
    /// Clamped to `.private_` when sensitivity is `.secret`: the capture gate
    /// rejects a secret+public row (substrate invariant I-22,
    /// SUBSTRATE_MATHEMATICS §13), so a secret classification always wins over
    /// the public source default.
    static func importExportability(
        label: String?,
        sensitivity: AdjectiveSensitivity
    ) -> AdjectiveExportability {
        if sensitivity == .secret { return .private_ }
        return label.flatMap { DrawerMapping.exportability(fromLabel: $0) } ?? .public_
    }
}
