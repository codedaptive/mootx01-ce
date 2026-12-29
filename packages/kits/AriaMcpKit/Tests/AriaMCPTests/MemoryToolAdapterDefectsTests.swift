// MemoryToolAdapterDefectsTests.swift
//
// Contract tests for the Anthropic `memory` tool adapter defects. This file holds the
// suite and the constants its tests share; the tests are in extensions, one file a topic:
//
//   +RunnerRefusals       Every runner refusal is an isError true text result with its
//                         text unchanged. The path guard is the one JSON-RPC refusal.
//   +WriteLimits          A 102400-byte cap on the resulting content of create, str_replace
//                         and insert; a storage failure while reading the wing, filing or
//                         withdrawing is an isError true result with its fixed text; a
//                         write that would leave a file empty is refused. A refused write
//                         files nothing.
//   +FiledDrawers         Create files the drawer unconfirmed, as mcpAgent, imported; every
//                         write is searchable after drain and records the "default"
//                         embedding id.
//   +PathGuard            The path guard is segment-aware, refuses any hidden component (a
//                         segment that begins with "."), and answers each check with the
//                         shared -32602 shape.
//   +ViewRange            view_range parses one rule, refuses non-integer elements, and never
//                         traps; the advertised view_range schema is the contract object.
//   +TextRules            The two ports agree on the scalar text rules and the insert rule.
//   +WrongTypedArguments  A wrong-typed argument is the shared -32602 shape.
//   +EstateRouting        The estateID check and the check order.
//   +Support              The harness and the assertions the pieces share.
//
// Each @Test is one contract vector or one refusal class. A test whose name
// ends in "(pin)" is a regression guard on existing behaviour; every other
// test covers one of the rules above.
//
// The four view_range vectors that could trap (a Swift trap ends the whole test
// process) are in the serialized suite `MemoryToolAdapterViewRangeTraps`
// (MemoryToolAdapterViewRangeTraps.swift), kept apart from the others.
//
// The fixture matches MemoryToolAdapterSensitivityTests: an in-memory estate
// with the memory tool enabled through the dispatcher's injected environment,
// never through the process environment.

import Testing
import Foundation
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
@testable import AriaMCP

@Suite("Anthropic memory tool defects", .serialized)
struct MemoryToolAdapterDefectsTests {

    // MARK: - Fixtures

    /// The content ceiling in UTF-8 bytes: 100 KB, the figure create uses.
    static let cap = 102_400
    /// One byte over the ceiling.
    static let overCap = 102_401
    /// The refusal for content over the ceiling, shared by all three writes.
    static let capRefusal = "Error: File content exceeds maximum size of 102400 bytes"
    /// The reply of a successful str_replace with no grant live.
    static let editedReply = "The memory file has been edited."
    /// The refusal for a view_range whose elements are not all integers.
    static let refusedRange = "Error: Invalid `view_range` parameter: elements must be integers"
    /// The view header for `/memories/t.txt`, the file the view_range vectors read.
    static let header6 = "Here's the content of /memories/t.txt with line numbers:\n"
    /// The whole view_range file, `a` / `b` / `c`, numbered from line 1.
    static let whole6 = MemoryToolAdapterDefectsTests.header6 + "     1\ta\n     2\tb\n     3\tc"
    /// Lines 2 to 3 of the view_range file.
    static let lines23 = MemoryToolAdapterDefectsTests.header6 + "     2\tb\n     3\tc"
}
