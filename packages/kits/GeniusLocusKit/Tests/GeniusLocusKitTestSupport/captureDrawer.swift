import Foundation
import GeniusLocusKit
import LocusKit

@discardableResult
public func captureDrawer(
    _ kit: GeniusLocusKit, _ handle: EstateHandle, tag: String, room: String = "sig-test-room",
    wing: String? = nil, sensitivity: AdjectiveSensitivity = .normal
) async throws -> Drawer {
    try await kit.capture(handle, CaptureFrame(
        content: "sig-test-content-\(tag)", channel: .typed, room: room,
        latticeAnchor: .udc("000"), addedBy: "sig-test", embeddingModelID: "test-model-v1",
        sensitivity: sensitivity, wing: wing),
        now: Date(timeIntervalSince1970: 1_750_000_000))
}
