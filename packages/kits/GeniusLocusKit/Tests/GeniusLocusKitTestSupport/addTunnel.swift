import Foundation
import GeniusLocusKit
import LocusKit

@discardableResult
public func addTunnel(
    _ kit: GeniusLocusKit, _ handle: EstateHandle,
    srcDrawerID: String? = nil, tgtDrawerID: String? = nil
) async throws -> Tunnel {
    try await kit.captureTunnel(handle, TunnelCaptureFrame(
        sourceWing: "sig-test-wing", sourceRoom: "sig-test-room",
        targetWing: "sig-test-wing", targetRoom: "sig-test-room", label: "sig-test-edge",
        addedBy: "sig-test", sourceDrawerId: srcDrawerID, targetDrawerId: tgtDrawerID,
        kind: .references), now: Date(timeIntervalSince1970: 1_750_000_000))
}
