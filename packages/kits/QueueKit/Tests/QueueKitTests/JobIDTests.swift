// JobIDTests.swift
//
// JobID (JobID.swift), in the supporting-type suite.

import Testing
import Foundation
@testable import QueueKit

extension SupportingTypeTests {

    @Test func jobIDIs32LowercaseHex() {
        let id = JobID.generate()
        #expect(id.rawValue.count == 32)
        #expect(id.rawValue.allSatisfy {
            ($0.isNumber || ($0 >= "a" && $0 <= "f"))
        })
    }
}
