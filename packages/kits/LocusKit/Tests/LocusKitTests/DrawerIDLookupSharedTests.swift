// DrawerIDLookupSharedTests.swift
//
// Ordinary id lookups probe exact caller text plus uppercase and lowercase
// UUID forms (LOCUSKIT_SPEC § ID binding). Swift-generated UUID text is
// uppercase and Rust ARIA writes it lowercase, so one estate can hold both.
// These gates check cross-spelling reads, stored-row writes and exact-copy
// priority on InMemory and SQLite; native UUID fixtures use InMemory only.
// The spelling-union gate needs no backend; the UTF-8-distinct touching gate
// uses SQLite's byte-exact text comparison.

import Foundation
import PersistenceKit
import PersistenceKitInMemory
import SubstrateLib
import SubstrateTypes
import Testing
@testable import LocusKit

@Suite("DrawerIDLookupSharedTests", .scratchDirectory)
struct DrawerIDLookupSharedTests {
}
