// SessionIDTests.swift
//
// SessionID (SessionID.swift), in the identifier-type suite.

import Testing
import Foundation
@testable import QueueKit

extension IdentifierTypeTests {

    // MARK: - SessionID

    @Test func sessionIDMintIsLowercaseUUID() {
        let id = SessionID.mint()
        // UUID string form: 36 chars, 4 hyphens, lowercased.
        #expect(id.rawValue.count == 36)
        #expect(id.rawValue.filter { $0 == "-" }.count == 4)
        #expect(id.rawValue == id.rawValue.lowercased())
        #expect(!id.rawValue.contains { $0.isUppercase })
    }

    @Test func sessionIDMintIsUnique() {
        #expect(SessionID.mint() != SessionID.mint())
    }

    @Test func sessionIDRawRepresentableAndCodable() throws {
        let s = SessionID(rawValue: "session-123")
        #expect(s.rawValue == "session-123")
        let data = try JSONEncoder().encode([s])
        let decoded = try JSONDecoder().decode([SessionID].self, from: data)
        #expect(decoded == [s])
    }
}
