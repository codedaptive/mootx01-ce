// makeEstate.swift
//
// A fresh in-memory estate holding the given captures, for the telemetry suites.

import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import CognitionKitTestSupport

/// Open a fresh in-memory, non-federating estate (no identity key store is
/// touched) and capture `contents` into it. Runs under the shared lock, because
/// the open and each capture emit GLK telemetry, which must not reach an
/// exclusive holder's sink. Call it before `withCognitionLock`, never inside
/// its body: a shared acquire waits for the exclusive holder to release, so a
/// call from inside never returns.
func makeEstate(
    capturing contents: [String]
) async throws -> (GeniusLocusKit, EstateHandle) {
    try await withSharedCognitionLock {
        let kit = GeniusLocusKit()
        let storage = InMemoryStorage(
            configuration: EstateConfiguration(
                estateID: UUID(), backend: .inMemory))
        let handle = try await kit.open(
            storage: storage,
            owner: OwnerCredentials(ownerIdentifier: "telemetry-test"), now: telemetryCaptureNow)
        for text in contents {
            let frame = CaptureFrame(
                content: text,
                channel: .typed,
                room: "test",
                latticeAnchor: .udc("540"),
                addedBy: "telemetry-tester",
                embeddingModelID: "test-v1")
            _ = try await kit.capture(handle, frame, now: telemetryCaptureNow)
        }
        return (kit, handle)
    }
}
