// PersistenceKitBackendExtensionsTextTests.swift
//
// The PersistenceKit backend refuses extension bytes that are not UTF-8 instead
// of storing "{}" in their place (QUEUEKIT_SPEC I-6, PERSISTENCEKIT_SPEC B-21).
// The suite's tests are in PersistenceKitBackend+WriteTests.swift.

import Foundation
import Testing
@testable import QueueKit

@Suite("PersistenceKitBackend extension text")
struct PersistenceKitBackendExtensionsTextTests {
}
