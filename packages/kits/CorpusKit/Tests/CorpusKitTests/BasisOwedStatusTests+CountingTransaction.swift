import Testing
import Foundation
import PersistenceKit
import CorpusKitProviders
@testable import CorpusKit
import CorpusKitTestSupport

extension BasisOwedStatusTests {
    struct CountingTransaction: StorageTransaction {
        let inner: any StorageTransaction
        let counters: ReadCounters

        var rowStore: any RowStore { CountingRowStore(inner: inner.rowStore, counters: counters) }
        var blobStore: any BlobStore { inner.blobStore }
        var auditLog: any AuditLog { inner.auditLog }
    }
}
