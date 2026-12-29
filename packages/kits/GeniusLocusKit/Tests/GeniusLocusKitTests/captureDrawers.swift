// captureDrawers.swift
// Captures distinct drawers for the DreamingQueueTests suite, so a recall has
// at least two rows to surface.

import Foundation
@testable import GeniusLocusKit

/// Capture `count` distinct drawers into the estate.
/// Each drawer has a unique content string so they are separate rows.
func captureDrawers(
    count: Int,
    kit: GeniusLocusKit,
    handle: EstateHandle
) async throws -> [Drawer] {
    var drawers: [Drawer] = []
    for i in 0..<count {
        let frame = CaptureFrame(
            content: "dreaming-test-drawer-\(i)-\(UUID().uuidString)",
            channel: .typed,
            room: "dreaming-test-room",
            latticeAnchor: .udc("000"),
            addedBy: "dreaming-queue-tests",
            embeddingModelID: "test-model-v1"
        )
        let drawer = try await kit.capture(handle, frame, now: dreamingCaptureNow.addingTimeInterval(TimeInterval(i)))
        drawers.append(drawer)
    }
    return drawers
}
