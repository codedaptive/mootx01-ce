// ProvenanceBitmapConformanceTests+CompositeRoundTrip.swift
// One provenance bitmap with all six fields set, read back through every Drawer accessor.
import Testing
@testable import LocusKit

extension ProvenanceBitmapConformanceTests {

    // MARK: - Full composite (all six axes simultaneously)

    /// sourceType=.observed(1) | channel=.mcpAgent(2)<<6 |
    /// confirmation=.userConfirmed(1)<<18 | confidence=.high(48)<<24 |
    /// sensitivity=.elevated(16)<<30 | enrichmentStatus=.qidCompleted(2)<<36
    @Test("Composite provenance bitmap round-trips through all six accessors (cookbook §2.5)")
    func compositeProvenanceRoundtrip() {
        let raw: Int64 =
            Int64(SourceType.observed.rawValue)
            | (Int64(Channel.mcpAgent.rawValue) << 6)
            | (Int64(LocusKit.Confirmation.userConfirmed.rawValue) << 18)
            | (Int64(Confidence.high.rawValue) << 24)
            | (Int64(Sensitivity.elevated.rawValue) << 30)
            | (Int64(EnrichmentStatus.qidCompleted.rawValue) << 36)

        let drawer = makeDrawer(provenance: raw)
        #expect(drawer.sourceType == .observed)
        #expect(drawer.channel == .mcpAgent)
        #expect(drawer.confirmation == .userConfirmed)
        #expect(drawer.confidence == .high)
        #expect(drawer.sensitivity == .elevated)
        #expect(drawer.enrichmentStatus == .qidCompleted)
        #expect(drawer.isUserConfirmed)
    }
}
