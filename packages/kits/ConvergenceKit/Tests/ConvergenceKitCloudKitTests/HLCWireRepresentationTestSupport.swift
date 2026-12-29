// HLCWireRepresentationTestSupport.swift
//
// The fixed row key shared by the HLCWireRepresentation suites (a) to (c):
// HLCWireRepresentationV2Tests.swift, FullWidthV2RoundTripTests.swift and
// RefusalMatrixTests.swift.

import Foundation

/// A fixed row key used across tests — deterministic, UUID-valid string.
let fixedRowKey = UUID(uuidString: "DEADBEEF-1234-5678-9ABC-DEF012345678")!
