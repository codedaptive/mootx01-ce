import Testing
import LocusKit
@testable import VaultKit

@Suite("DrawerMapping tunnel signature")
struct DrawerMappingTunnelSignatureTests {
    @Test func tunnelSignatureIsTheFivePartKey() {
        #expect(DrawerMapping.tunnelSignature(sourceWing: "w", sourceRoom: "r", targetRoom: "T/R", label: "x\u{1F}y", kind: .references) == "1:w1:r3:T/R3:x\u{1F}y1:1")
    }

    @Test func tunnelCollisionPairDiffers() {
        let a = DrawerMapping.tunnelSignature(sourceWing: "w", sourceRoom: "r", targetRoom: "T/R", label: "x\u{1F}y", kind: .references)
        let b = DrawerMapping.tunnelSignature(sourceWing: "w", sourceRoom: "r", targetRoom: "T/R\u{1F}x", label: "y", kind: .references)
        #expect(a != b)
    }

    @Test(arguments: [
        ("other", "r", "T/R", "label", TunnelKind.references, false),
        ("w", "other", "T/R", "label", TunnelKind.references, false),
        ("w", "r", "other", "label", TunnelKind.references, false),
        ("w", "r", "T/R", "other", TunnelKind.references, false),
        ("w", "r", "T/R", "label", TunnelKind.blocks, false),
        ("w", "r", "T/R", "label", TunnelKind.references, true),
    ])
    func tunnelEachPartMatters(wing: String, room: String, target: String, label: String, kind: TunnelKind, equal: Bool) {
        let base = DrawerMapping.tunnelSignature(sourceWing: "w", sourceRoom: "r", targetRoom: "T/R", label: "label", kind: .references)
        let actual = DrawerMapping.tunnelSignature(sourceWing: wing, sourceRoom: room, targetRoom: target, label: label, kind: kind)
        #expect((base == actual) == equal)
    }
}
