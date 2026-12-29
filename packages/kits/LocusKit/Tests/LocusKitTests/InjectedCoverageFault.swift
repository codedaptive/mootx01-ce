// InjectedCoverageFault.swift
// The error InjectingStorage throws to fail a coverage bracket in FoldInParityTests.

import Foundation
import IntellectusLib
import PersistenceKit
import PersistenceKitInMemory
import SubstrateTypes
import Testing
@testable import LocusKit

/// The failure `InjectingStorage` throws for a `.readCommitted` bracket while coverage is set to fail.
struct InjectedCoverageFault: Error, Sendable {}
