import Foundation
import Testing
@testable import AriaMCP
import AriaMCPWire
import LocusKit

@Suite("AriaV2ContradictionsService+FiledResult")
struct AriaV2ContradictionsServiceFiledResultTests {
    @Test func createdResult() {
        let tunnel = makeTunnel(id: "AaAaAAAA-BbBb-4CcC-8DdD-EeEeEEEEEEEE", operationalBitmap: 8)

        #expect(AriaV2ContradictionsService.filedResult(outcome: .created(tunnel))
            == .object([
                "status": .string("created"),
                "tunnel_id": .string("aaaaaaaa-bbbb-4ccc-8ddd-eeeeeeeeeeee"),
                "lifecycle": .string("proposed"),
            ]))
    }

    @Test func existingResult() {
        let tunnel = makeTunnel(id: "FfFfFFFF-AaAa-4BbB-8CcC-DdDdDDDDDDDD", operationalBitmap: 16)

        #expect(AriaV2ContradictionsService.filedResult(outcome: .existing(tunnel))
            == .object([
                "status": .string("existing"),
                "tunnel_id": .string("ffffffff-aaaa-4bbb-8ccc-dddddddddddd"),
                "lifecycle": .string("superseded"),
            ]))
    }

    @Test func settledResult() {
        #expect(AriaV2ContradictionsService.filedResult(outcome: .settled)
            == .object([
                "status": .string("settled"),
            ]))
    }

    private func makeTunnel(id: String, operationalBitmap: Int64) -> Tunnel {
        Tunnel(
            id: id,
            sourceWing: "Wing", sourceRoom: "Room", sourceDrawerId: "source",
            targetWing: "Wing", targetRoom: "Room", targetDrawerId: "target",
            label: "contradiction", kind: .contradicts, operationalBitmap: operationalBitmap,
            addedBy: "test", filedAt: Date(timeIntervalSince1970: 1_700_000_000)
        )
    }
}
