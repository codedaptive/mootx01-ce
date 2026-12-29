// ResidentArrayStoreTests+Fixtures.swift
//
// The scratch sidecar URL of ResidentArrayStoreTests (ResidentArrayStoreTests.swift).

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

extension ResidentArrayStoreTests {
    /// A .vec path in the test's scratch directory, removed when the test ends.
    func tmpURL() -> URL {
        scratchURL("synapsekit-lane-a", "vec")
    }
}
