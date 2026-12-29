// RowStateErrorTests.swift

import Foundation
import Testing
@testable import SubstrateTypes

extension RowStateTests {

    @Test("RowStateError is Equatable over its associated values")
    func rowStateErrorEquatable() {
        #expect(RowStateError.illegalTransition(.active, .retract)
                == RowStateError.illegalTransition(.active, .retract))
        #expect(RowStateError.illegalTransition(.active, .retract)
                != RowStateError.illegalTransition(.pending, .retract))
    }
}
