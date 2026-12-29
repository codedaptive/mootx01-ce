// SharedStoreRegistryTests+Sidecars.swift: a second opener's sidecar is refused or matched as a normalised path.

import Testing
import Foundation
import PersistenceKit
import PersistenceKitInMemory
@testable import SynapseKit

extension SharedStoreRegistryTests {
    @Test func aSecondOpenerWithADifferentSidecarIsRefused() throws {
        let storage = inMemory()
        let first = try VectorStore.shared(for: storage)
        let sidecar = scratchURL("synapsekit-shared", "vec")
        #expect {
            _ = try VectorStore.shared(for: storage, sidecarURL: sidecar)
        } throws: { error in
            if case .storeConfigurationMismatch = error as? SynapseKitError { return true }
            return false
        }
        // The same configuration still resolves to the first store.
        let again = try VectorStore.shared(for: storage)
        #expect(first === again)
    }

    @Test func sidecarsAreComparedAsNormalisedPaths() throws {
        let directory = scratchURL("synapsekit-shared-sidecar", "d")
        let plain = directory.appendingPathComponent("estate.vectors.vec")
        let storage = inMemory()
        let first = try VectorStore.shared(for: storage, sidecarURL: plain)

        // `/x/./y`, `/x/sub/../y` and `/x/y/` name the sidecar `/x/y` names.
        let spellings = [
            URL(fileURLWithPath: directory.path + "/./estate.vectors.vec"),
            URL(fileURLWithPath: directory.path + "/sub/../estate.vectors.vec"),
            URL(fileURLWithPath: directory.path + "//estate.vectors.vec/"),
        ]
        for spelling in spellings {
            #expect(try VectorStore.shared(for: storage, sidecarURL: spelling) === first,
                    "\(spelling.path) was not treated as \(plain.path)")
        }

        // A different path is a different sidecar, and is refused.
        let refused = [
            directory.appendingPathComponent("other.vectors.vec"),
            URL(fileURLWithPath: directory.path + "/sub/estate.vectors.vec"),
            URL(fileURLWithPath: directory.path + "/../estate.vectors.vec"),
        ]
        for other in refused {
            #expect {
                _ = try VectorStore.shared(for: storage, sidecarURL: other)
            } throws: { error in
                if case .storeConfigurationMismatch = error as? SynapseKitError { return true }
                return false
            }
        }
    }
}
