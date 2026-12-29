import CorpusKit
import CorpusKitWholeRecordDense
import EngramLib
import Foundation
import MootProductIdentity
import OSLog
import LocusKit
import SubstrateML
import SynapseKit

extension Int {
    /// `self * factor`, or `Int.max` where the product overflows: a caller may
    /// pass `Int.max` as a limit, and the over-fetch multiples of it must not trap.
    func saturatingMultiplied(by factor: Int) -> Int {
        let (product, overflow) = multipliedReportingOverflow(by: factor)
        return overflow ? .max : product
    }
}
