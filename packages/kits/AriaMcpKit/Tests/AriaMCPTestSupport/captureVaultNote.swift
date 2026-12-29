import Foundation
import GeniusLocusKit
import LocusKit

/// Files `content` into `room` of `handle` as a typed capture at
/// `pinnedCaptureInstant`, and returns the new drawer's id.
@discardableResult
package func captureVaultNote(
    _ kit: GeniusLocusKit, _ handle: EstateHandle,
    content: String, room: String
) async throws -> String {
    let frame = CaptureFrame(
        content: content,
        channel: .typed,
        room: room,
        latticeAnchor: .udc("004"),
        addedBy: "vault-tests",
        embeddingModelID: "test-model-v1")
    return try await kit.capture(handle, frame, now: pinnedCaptureInstant).id
}
