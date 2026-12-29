// ToolNameTests.swift
//
// ToolName (ToolName.swift), in the identifier-type suite.

import Testing
import Foundation
@testable import QueueKit

extension IdentifierTypeTests {

    // MARK: - ToolName

    @Test func toolNameRawRepresentableAndCodable() throws {
        let t = ToolName(rawValue: "Read")
        #expect(t.rawValue == "Read")
        #expect(ToolName(rawValue: "Read") == t)
        #expect(ToolName(rawValue: "Write") != t)
        let data = try JSONEncoder().encode([t])
        let decoded = try JSONDecoder().decode([ToolName].self, from: data)
        #expect(decoded == [t])
    }
}
