import Foundation
import LocusKit

/// Seed a drawer into an estate and return it.
@discardableResult
public func seedDrawer(
    in estate: Estate,
    subject: String = "Test subject",
    content: String = "Test content",
    wing: String = "test",
    room: String = "inbox"
) async throws -> Drawer {
    try await estate.capture(CaptureFrame(
        content: content,
        channel: .typed,
        room: room,
        latticeAnchor: .udc("001"),
        addedBy: "review-test-seeder",
        embeddingModelID: "test-model-v1",
        wing: wing,
        subject: subject
    ), now: try await nextSeedInstant(in: estate))
}
