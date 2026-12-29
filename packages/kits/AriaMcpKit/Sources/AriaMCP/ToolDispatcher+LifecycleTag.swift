// Scoped imports: pull ONLY the lifecycle-cluster classifier from
// SubstrateTypes. A blanket `import SubstrateTypes` collides with LocusKit
// on `LatticeAnchor.udc` (both modules export `LatticeAnchor`), so we import
// just the two enums the fact-timeline tag needs.
import enum SubstrateTypes.RowState
import enum SubstrateTypes.RowStateCluster

extension ToolDispatcher {
    private static func clusterLabel(_ cluster: RowStateCluster) -> String {
        switch cluster {
        case .a: return "A"
        case .b: return "B"
        case .c: return "C"
        }
    }

    /// Shared lifecycle projection retained for the conformance
    /// suite; the selected timeline surface uses the same state automaton.
    static func lifecycleTag(forAdjectiveBitmap adjectiveBitmap: Int64) -> String {
        let stateRaw = UInt8(adjectiveBitmap & 0x3F)
        switch RowState.cluster(ofRawState: stateRaw) {
        case .a:
            return "active"
        case .some(let cluster):
            return "retired(\(clusterLabel(cluster)))"
        case nil:
            return "unknown(\(stateRaw))"
        }
    }
}
