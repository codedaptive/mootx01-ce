import CorpusKit
@_spi(Testing) import CorpusKitProviders
import Foundation
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import SubstrateTypes
import Testing
@testable import GeniusLocusKit
import GeniusLocusKitTestSupport

@Suite("PPMI public source mutation hooks")
struct P06SourceMutationHooksTests {
    static let captureNow = Date(timeIntervalSince1970: 1_709_618_828)
}
