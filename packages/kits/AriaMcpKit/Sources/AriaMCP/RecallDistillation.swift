import ContextDistillLib
import Foundation
import MootProductIdentity

/// Whole-document v23.2 recall; unusually fragmented sources remain intact.
public enum RecallDistillation {
    public static let converter: ContextDistillConverter = .intentSpanV23Attributed

    /// Construction defaults read the user's own settings; there is no product
    /// constant on purpose, because a constant would ignore those settings. A host
    /// may inject its own limits instead. Default construction in tests reads the
    /// developer's real config.json. The intent-span render path does not read
    /// the limits, but Skim's complete-form render does.
    static func referenceExpansionLimits(configurationDirectory: URL) -> ReferenceExpansionLimits {
        ReferenceExpansionLimits(settings: MootProductIdentity.Settings.load(configurationDirectory: configurationDirectory))
    }

    static func render(_ original: String, limits: ReferenceExpansionLimits) -> String {
        // The intent-span converter path does not read these limits, but the
        // ContextDistiller initializer requires them for its complete-form path.
        let result = ContextDistiller(referenceExpansionLimits: limits).distill(DistillationInput(original: original), converter: converter, boundedSelection: true)
        return result.selectionDetails["compression_skipped"] as? Bool == true ? original : result.aiText
    }
}
