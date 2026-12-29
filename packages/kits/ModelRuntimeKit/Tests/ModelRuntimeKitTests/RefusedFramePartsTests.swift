import Foundation
import Testing
@testable import ModelRuntimeKit

@Suite("Refused frame parts")
struct RefusedFramePartsTests {
    static let refusedDescriptor = #"""
    {"packageID":"p","checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":"arch","precision":"fp16","backendABI":"abi","adapterVersion":"a","supportedTaskKinds":["\u212A","K"],"languages":["en"],"inputLimit":8,"outputLimit":0,"installedBytes":0,"estimatedPeakBytes":1}
    """#

    @Test(arguments: [
        ("refused descriptor", #"""
        {"protocolVersion":6,"requestId":1,"classifierLoad":{"descriptor":\#(Self.refusedDescriptor)}}
        """#, "p", [[0xE2, 0x84, 0xAA], [0x4B]]),
        ("no classifierLoad", #"{"protocolVersion":6,"requestId":1,"health":{}}"#, nil, nil),
    ] as [(String, String, String?, [[UInt8]]?)])
    func frameHeader(_ name: String, _ json: String, _ packageID: String?, _ taskKindBytes: [[UInt8]]?) throws {
        let wire = try JSONDecoder().decode(MootAIProtocol.FrameHeader.self, from: Data(json.utf8))
            .classifierLoad?.descriptor
        #expect(wire?.packageID == packageID)
        #expect(wire?.supportedTaskKinds.map { Array($0.utf8) } == taskKindBytes)
    }

    @Test func refusedClassifierLoadFromPayload() throws {
        let refused = try MootAIProtocol.RefusedClassifierLoad(payload: Data(#"""
        {"protocolVersion":6,"requestId":7,"classifierLoad":{"descriptor":\#(Self.refusedDescriptor)}}
        """#.utf8))
        #expect(refused.protocolVersion == 6)
        #expect(refused.requestID == 7)
        #expect(refused.packageID == "p")
        #expect(refused.operationCount == 1)
    }

    @Test func refusedClassifierLoadRefusesMalformedSibling() {
        #expect(throws: DecodingError.self) {
            try MootAIProtocol.RefusedClassifierLoad(payload: Data(#"""
            {"protocolVersion":6,"requestId":7,"classifierLoad":{"descriptor":\#(Self.refusedDescriptor)},"classify":{"packageId":"p","text":"t","labels":[],"multiLabel":false,"taskRecipe":"r","limit":"x","deadlineUnixMilliseconds":1}}
            """#.utf8))
        }
    }

    @Test func plainDecoderRefusesNonASCIIDescriptor() {
        #expect(throws: RuntimeFailure.unsupportedPackage) {
            try JSONDecoder().decode(ModelPackageDescriptor.self, from: Data(Self.refusedDescriptor.utf8))
        }
    }

    @Test(arguments: [
        (5, 1, "mootai", "unsupported mootai protocol 5"),
        (6, 2, "classifier worker", "classifier worker request must select exactly one operation"),
        (6, 1, "mootai", nil),
        (5, 2, "mootai", "unsupported mootai protocol 5"),
    ] as [(UInt32, Int, String, String?)])
    func envelopeFailure(_ version: UInt32, _ operationCount: Int, _ serving: String, _ error: String?) {
        #expect(MootAIProtocol.envelopeFailure(requestID: 9, protocolVersion: version,
                                               operationCount: operationCount, serving: serving)?.error == error)
    }

    @Test(arguments: [
        ("runtime failure", RuntimeFailure.assetMismatch, .assetMismatch),
        ("not hosted", ModelHostError.notHosted("p"), .unsupportedPackage),
        ("unloaded", ModelHostError.unloaded("p"), .unavailableBackend),
        ("engine refusal", ModelEngineRefusal(model: "p", reason: "no ANE resources"), .resourceDenied),
        ("unrelated error", CancellationError(), .unavailableBackend),
    ] as [(String, any Error, RuntimeFailure)])
    func runtimeFailureForLoadError(_ name: String, _ error: any Error, _ expected: RuntimeFailure) {
        #expect(ModelHostError.runtimeFailure(forLoadError: error) == expected)
    }
}
