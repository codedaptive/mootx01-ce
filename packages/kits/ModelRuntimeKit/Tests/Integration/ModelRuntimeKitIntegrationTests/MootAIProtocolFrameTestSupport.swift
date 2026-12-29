import Foundation
import ModelRuntimeKit

let refusedFixture = #"""
{"protocolVersion":6,"requestId":1,"classifierLoad":{"descriptor":{"packageID":"p","checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":"arch","precision":"fp16","backendABI":"abi","adapterVersion":"a","supportedTaskKinds":["\u212A","K"],"languages":["en"],"inputLimit":8,"outputLimit":0,"installedBytes":0,"estimatedPeakBytes":1}}}
"""#

let refusedID7 = refusedFixture.replacingOccurrences(of: #""requestId":1"#, with: #""requestId":7"#)
let asciiID7 = refusedID7.replacingOccurrences(of: #"["\u212A","K"]"#, with: #"["K"]"#)

enum FrameExpectation: Sendable {
    case refused(UInt32)
    case request
    case fault(String)
}

let frameCases: [(String, String, FrameExpectation)] = [
    ("non-ASCII task", refusedID7, .refused(6)),
    ("non-ASCII language", asciiID7.replacingOccurrences(of: #""languages":["en"]"#,
                                                          with: #""languages":["\u00E9"]"#), .refused(6)),
    ("valid", asciiID7, .request),
    ("wrong version", refusedID7.replacingOccurrences(of: #""protocolVersion":6"#,
                                                         with: #""protocolVersion":5"#), .refused(5)),
    ("two operations", refusedID7.replacingOccurrences(of: #""estimatedPeakBytes":1}}}"#,
        with: #""estimatedPeakBytes":1}},"classifierUnload":{"packageId":"p"}}"#), .refused(6)),
    ("malformed sibling", refusedID7.replacingOccurrences(of: #""estimatedPeakBytes":1}}}"#,
        with: #""estimatedPeakBytes":1}},"classify":{"packageId":"p","text":"t","labels":[],"multiLabel":false,"taskRecipe":"r","limit":"x","deadlineUnixMilliseconds":0}}"#), .fault("limit")),
    ("fractional limit", refusedID7.replacingOccurrences(of: #""inputLimit":8"#, with: #""inputLimit":8.5"#), .fault("inputLimit")),
    ("negative limit", refusedID7.replacingOccurrences(of: #""inputLimit":8"#, with: #""inputLimit":-1"#), .fault("inputLimit")),
    ("malformed JSON", "{", .fault("malformed JSON"))
]

func classifierLoadJSON(inputLimit: String = "8", assetBytes: String = "4") -> String {
    #"""
    {"protocolVersion":6,"requestId":1,"classifierLoad":{"descriptor":{"packageID":"p","checkpointRevision":"r","assets":[{"name":"n","path":"/m/n","sha256":"","bytes":\#(assetBytes)}],"tokenizerHash":"","architecture":"arch","precision":"fp16","backendABI":"abi","adapterVersion":"a","supportedTaskKinds":["K"],"languages":["en"],"inputLimit":\#(inputLimit),"outputLimit":0,"installedBytes":0,"estimatedPeakBytes":1}}}
    """#
}

func writeFrame(_ json: String, to handle: FileHandle) throws {
    let payload = Data(json.utf8)
    let length = UInt32(payload.count)
    try handle.write(contentsOf: Data([
        UInt8((length >> 24) & 0xff), UInt8((length >> 16) & 0xff),
        UInt8((length >> 8) & 0xff), UInt8(length & 0xff)
    ]) + payload)
}

struct FrameBackend: ModelRuntimeBackend {
    func classify(_ request: ClassificationRequest) async throws -> RuntimeClassification {
        RuntimeClassification(requestID: request.requestID,
            scores: request.labels.map { RuntimeScore(labelID: $0.id, value: 0.5) },
            coveredLabels: request.labels.count, truncated: false)
    }
    func generate(_ request: StructuredGenerationRequest) async throws -> RuntimeGeneration {
        throw RuntimeFailure.unsupportedPackage
    }
    func cancel(requestID: UUID) async {}
    func observedMemory(now: Date) async -> RuntimeMemorySample {
        .init(residentBytes: nil, workerBytes: nil, sampledAt: now)
    }
    func unload() async {}
}
