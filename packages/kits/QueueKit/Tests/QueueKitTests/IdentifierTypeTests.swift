// IdentifierTypeTests.swift
//
// The suite for StreamID, SessionID, ToolName and MissionContext
// (QUEUEKIT_INTERFACE § 2). Its tests are in StreamIDTests.swift,
// SessionIDTests.swift, ToolNameTests.swift and MissionContextTests.swift.
// No filesystem, no timing, no shared state. SessionID.mint() produces
// fresh UUID values per call; assertions check stable properties
// (lowercase UUID format, uniqueness) rather than fixed values.

import Testing
import Foundation
@testable import QueueKit

@Suite("Identifier & context types (QUEUEKIT_INTERFACE § 2)")
struct IdentifierTypeTests {
}
