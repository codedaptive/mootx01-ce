import Foundation
import PersistenceKit
import SubstrateTypes

extension CorpusIngestAccountingSchema {
    /// CIMV v1 preserves sorted raw UTF-8 version identities and opaque codec bytes.
    static func encodeBindings(_ bindings: [CorpusAccountingVersionBinding]) throws -> Data {
        var output = Data("CIMV\u{1}".utf8)
        try appendLength(bindings.count, to: &output)
        var previous: String?
        for binding in bindings {
            try checkIdentity(binding.modelVersion, after: previous)
            try appendField(binding.modelVersion.utf8, to: &output)
            try appendField(binding.codecIdentity, to: &output)
            previous = binding.modelVersion
        }
        return output
    }

    static func decodeBindings(_ bytes: Data) throws -> [CorpusAccountingVersionBinding] {
        var frame = AccountingFrameReader(bytes)
        try frame.header("CIMV")
        // Even an empty pair requires two length prefixes. Bound the count before allocation.
        let count = try frame.count(minimumEntryBytes: 8)
        var bindings: [CorpusAccountingVersionBinding] = []
        for _ in 0..<count {
            let version = try frame.text()
            try checkIdentity(version, after: bindings.last?.modelVersion)
            bindings.append(CorpusAccountingVersionBinding(
                modelVersion: version, codecIdentity: try frame.field()))
        }
        try frame.finish()
        return bindings
    }

    /// CIAT v1 describes accounting tokens, not canonical-source content or a reservation.
    static func encodeSnapshot(_ snapshot: CorpusAccountingSnapshot) throws -> Data {
        var output = Data("CIAT\u{1}".utf8)
        appendCounter(try nonnegative(snapshot.estateEpoch), to: &output)
        appendCounter(try nonnegative(snapshot.estateRevision), to: &output)
        try appendLength(snapshot.resources.count, to: &output)
        var previous: String?
        for resource in snapshot.resources {
            try checkIdentity(resource.modelID, after: previous)
            try appendField(resource.modelID.utf8, to: &output)
            appendCounter(try positive(resource.accountingEpoch), to: &output)
            appendCounter(try positive(resource.revision), to: &output)
            try appendField(encodeBindings(resource.modelVersions), to: &output)
            previous = resource.modelID
        }
        return output
    }

    static func decodeSnapshot(_ bytes: Data) throws -> CorpusAccountingSnapshot {
        var frame = AccountingFrameReader(bytes)
        try frame.header("CIAT")
        let epoch = try nonnegative(frame.counter())
        let revision = try nonnegative(frame.counter())
        // Two field prefixes, two counters and the complete nine-byte empty CIMV.
        let count = try frame.count(minimumEntryBytes: 33)
        var resources: [CorpusAccountingResourceToken] = []
        for _ in 0..<count {
            let model = try frame.text()
            try checkIdentity(model, after: resources.last?.modelID)
            resources.append(CorpusAccountingResourceToken(
                modelID: model, accountingEpoch: try positive(frame.counter()),
                revision: try positive(frame.counter()), modelVersions: try decodeBindings(frame.field())))
        }
        try frame.finish()
        return CorpusAccountingSnapshot(estateEpoch: epoch, estateRevision: revision, resources: resources)
    }

    private static func appendLength(_ length: Int, to output: inout Data) throws {
        guard let count = UInt32(exactly: length) else {
            throw CorpusKitError.decodingFailure("Accounting frame length exceeds u32")
        }
        for shift in stride(from: 0, through: 24, by: 8) {
            output.append(UInt8((count >> shift) & 0xFF))
        }
    }

    private static func appendField<Bytes: Collection>(_ bytes: Bytes, to output: inout Data) throws
    where Bytes.Element == UInt8 {
        try appendLength(bytes.count, to: &output)
        output.append(contentsOf: bytes)
    }

    private static func appendCounter(_ value: Int64, to output: inout Data) {
        let bits = UInt64(bitPattern: value)
        for shift in stride(from: 0, through: 56, by: 8) {
            output.append(UInt8((bits >> shift) & 0xFF))
        }
    }
}
