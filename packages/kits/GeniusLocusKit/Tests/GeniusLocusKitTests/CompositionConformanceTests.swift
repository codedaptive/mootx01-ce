// CompositionConformanceTests.swift
//
// Composition conformance fixtures that prove the
// whole GeniusLocusKit stack holds together over multiple estates.
//
// This file exercises the surfaces that compose the stack: multi-estate
// coordination, the unified nine-verb surface, the unified audit log and
// projection, the standing-signal scheduler, the matrix tier, and the
// training daemon, in one fixture per composition invariant. Where a
// single existing test covers one slice in isolation, the fixtures here
// connect slices into the end-to-end shape the composition's
// done-definition asks for.
//
// All-new fixtures, no production code modified.
//
// The @Test cases live in CompositionConformanceTests+EstateAndVerbs.swift and
// CompositionConformanceTests+AuditAndTraining.swift.

import Testing
import SubstrateTypes
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import GeniusLocusKit

@Suite("Composition conformance")
struct CompositionConformanceTests {
    static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)

    // MARK: - Fixtures

    /// Build an in-memory storage with custom zoom window, mirroring
    /// the pattern used by `CrossEstateOverlapTests`. The fan-out
    /// behaviour depends on the window the manifest carries, so the
    /// fixture writes the window through `DrawerStore.setMeta` before
    /// the estate is created.
    func storage(zoomLow low: Int, high: Int) async throws -> InMemoryStorage {
        let storage = InMemoryStorage(configuration: EstateConfiguration(
            estateID: UUID(), backend: .inMemory
        ))
        let store = try await DrawerStore(storage: storage, now: fixedReferenceTime)
        try await store.setMeta(key: "zoom_window_low", value: String(low))
        try await store.setMeta(key: "zoom_window_high", value: String(high))
        return storage
    }

    func captureFrame(tag: String, room: RoomID) -> CaptureFrame {
        CaptureFrame(
            content: "content-\(tag)",
            channel: .typed,
            room: room,
            latticeAnchor: .udc("004"),
            addedBy: "composition-conformance",
            embeddingModelID: "model-v1"
        )
    }
}
