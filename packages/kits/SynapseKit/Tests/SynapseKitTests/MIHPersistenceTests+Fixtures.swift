// MIHPersistenceTests+Fixtures.swift
//
// The scratch sidecar URL of MIHPersistenceTests (MIHPersistenceTests.swift).

import Testing
import Foundation
import EngramLib
@testable import SynapseKit

extension MIHPersistenceTests {
    /// A .vec path in the test's scratch directory, removed when the test ends.
    func tmpURL() -> URL {
        scratchURL("synapsekit-mih", "vec")
    }
}
