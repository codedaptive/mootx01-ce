// EstateProvisionErrorTests.swift
// T10–T11: stale-handle errors, plus invalid-manifest refusals at provision.
// EstateProvisionLifecycleTests.swift describes T10–T11 and lists the shared helpers; the
// invalid-manifest refusals are explained at their tests below.

import Testing
import GeniusLocusKitTestSupport
import GeniusLocusKit

// MARK: - T10–T11: error paths for stale handles

@Suite("EstateProvision — error paths", .scratchDirectory)
struct EstateProvisionErrorTests {

    @Test
    func quiesceOnClosedHandleThrowsEstateNotOpen() async throws {
        // Provision then close; the handle is now stale. quiesce must raise estateNotOpen.
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: provisionTestOwner, params: locusOnlyParams(), now: fixedReferenceTime
        )
        try await kit.close(handle)
        do {
            try await kit.quiesce(handle)
            Issue.record("Expected estateNotOpen but quiesce succeeded on closed handle")
        } catch let error as GeniusLocusKitError {
            switch error {
            case .estateNotOpen:
                break // expected
            default:
                Issue.record("Expected estateNotOpen but got: \(error)")
            }
        }
    }

    @Test
    func drainOnClosedHandleThrowsEstateNotOpen() async throws {
        let kit = GeniusLocusKit()
        let storage = makeInMemoryStorage()
        let handle = try await kit.provision(
            newDatabase: try await newEstateDatabase(storage),
            storage: storage, owner: provisionTestOwner, params: locusOnlyParams(), now: fixedReferenceTime
        )
        try await kit.close(handle)
        do {
            try await kit.drain(handle)
            Issue.record("Expected estateNotOpen but drain succeeded on closed handle")
        } catch let error as GeniusLocusKitError {
            switch error {
            case .estateNotOpen:
                break // expected
            default:
                Issue.record("Expected estateNotOpen but got: \(error)")
            }
        }
    }

    @Test
    func provisionWithEmptyNameThrowsInvalidManifest() async throws {
        let kit = GeniusLocusKit()
        let badParams = EstateProvisionParams(
            estateName: "",
            kind: .glk,
            zoomWindowLow: 0,
            zoomWindowHigh: 5,
            frameworkProfile: "SomeProfile",
            syncMode: .none,
            lifetime: .ephemeral
        )
        do {
            let storage = makeInMemoryStorage()
            _ = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage,
                                        owner: provisionTestOwner, params: badParams, now: fixedReferenceTime)
            Issue.record("Expected invalidManifest for empty estate name")
        } catch let error as GeniusLocusKitError {
            switch error {
            case .invalidManifest(let key, _):
                #expect(key == "estate_name")
            default:
                Issue.record("Expected invalidManifest but got: \(error)")
            }
        }
    }

    @Test
    func provisionWithInvertedZoomWindowThrowsInvalidManifest() async throws {
        let kit = GeniusLocusKit()
        let badParams = EstateProvisionParams(
            estateName: "InvertedWindow",
            kind: .glk,
            zoomWindowLow: 10,
            zoomWindowHigh: 3, // inverted
            frameworkProfile: "P",
            syncMode: .none,
            lifetime: .ephemeral
        )
        do {
            let storage = makeInMemoryStorage()
            _ = try await kit.provision(newDatabase: try await newEstateDatabase(storage), storage: storage,
                                        owner: provisionTestOwner, params: badParams, now: fixedReferenceTime)
            Issue.record("Expected invalidManifest for inverted zoom window")
        } catch let error as GeniusLocusKitError {
            switch error {
            case .invalidManifest(let key, _):
                #expect(key == "zoom_window")
            default:
                Issue.record("Expected invalidManifest but got: \(error)")
            }
        }
    }
}
