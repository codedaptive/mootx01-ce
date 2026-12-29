// AriaV2MemoryOperationsTests+Fakes.swift: the memory backend and usage ledger doubles the typed memory operation tests drive.
import ContextDistillLib
import Foundation
import GeniusLocusKit
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import Testing
@testable import AriaMCP

extension AriaV2MemoryOperationsTests {
    actor FakeMemoryBackend: AriaV2MemoryBackend {
        let records: [AriaV2MemoryRecord]
        let readbackRecords: [AriaV2MemoryRecord]
        private(set) var fileCalls = 0

        init(records: [AriaV2MemoryRecord], readbackRecords: [AriaV2MemoryRecord]? = nil) {
            self.records = records
            self.readbackRecords = readbackRecords ?? records
        }

        func file(_ request: AriaV2FileMemoryRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2MemoryRecord {
            fileCalls += 1
            return records[0]
        }

        func search(_ request: AriaV2MemorySearchRequest, context: AriaV2MemoryOperationContext) async throws -> AriaV2SearchResult {
            // Test fake skips synthesis and packager; no answer block is produced.
            let pairs = records.map { ($0, 0.75) }
            return AriaV2SearchResult(records: pairs, answerBlock: nil, totalCount: pairs.count)
        }

        func get(_ request: AriaV2MemoryGetRequest, context: AriaV2MemoryOperationContext) async throws -> [AriaV2MemoryRecord] {
            readbackRecords.filter { request.memoryIDs.contains($0.memoryID) }
        }
    }

    actor FakeLedger: AriaV2MemoryUsageLedger {
        private(set) var surfaced: [UUID] = []
        private(set) var dereferenced: [UUID] = []

        func recordSurfaced(_ memoryIDs: [UUID], estateID: UUID, callerID: String, at: Date) async { surfaced = memoryIDs }
        func recordDereferenced(_ memoryIDs: [UUID], estateID: UUID, callerID: String, at: Date) async { dereferenced = memoryIDs }
    }
}
