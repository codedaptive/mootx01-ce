import Foundation
import Testing
import ModelRuntimeKit

@Suite("MootAIProtocol frames")
struct MootAIProtocolFrameTests {
    @Test(arguments: frameCases)
    func readRequest(_ name: String, _ json: String, _ expected: FrameExpectation) throws {
        let pipe = Pipe()
        defer { try? pipe.fileHandleForReading.close(); try? pipe.fileHandleForWriting.close() }
        try writeFrame(json, to: pipe.fileHandleForWriting)
        do {
            let frame = try MootAIProtocol.readRequest(from: pipe.fileHandleForReading)
            switch expected {
            case .refused(let version):
                guard case .refusedClassifierLoad(let refused) = frame else {
                    Issue.record("Expected refused classifier load for \(name)")
                    return
                }
                #expect(refused.requestID == 7)
                #expect(refused.packageID == "p")
                #expect(refused.protocolVersion == version)
            case .request:
                guard case .request(let request) = frame else {
                    Issue.record("Expected request for \(name)")
                    return
                }
                #expect(request.requestID == 7)
                #expect(request.classifierLoad?.descriptor.packageID == "p")
            case .fault:
                Issue.record("Expected protocol decode fault for \(name)")
            }
        } catch MootAIProtocol.ProtocolError.decode(let reason) {
            guard case .fault(let token) = expected else {
                Issue.record("Unexpected decode fault for \(name): \(reason)")
                return
            }
            #expect(reason.contains(token))
        } catch {
            Issue.record("Unexpected error for \(name): \(error)")
        }
    }

    @Test func readStillRejectsUnsupportedDescriptor() throws {
        let pipe = Pipe()
        defer { try? pipe.fileHandleForReading.close(); try? pipe.fileHandleForWriting.close() }
        try writeFrame(refusedID7, to: pipe.fileHandleForWriting)
        do {
            _ = try MootAIProtocol.read(MootAIProtocol.Request.self, from: pipe.fileHandleForReading)
            Issue.record("Expected a decode refusal")
        } catch MootAIProtocol.ProtocolError.decode(let reason) {
            #expect(reason == "unsupportedPackage")
        } catch {
            Issue.record("Expected ProtocolError.decode, got \(error)")
        }
    }

    @Test(arguments: ["inputLimit", "assetBytes"], [
        (text: "9007199254740992", expected: 9_007_199_254_740_992),
        (text: "9007199254740992.0", expected: 9_007_199_254_740_992),
        (text: "-0.0", expected: 0),
        (text: "9007199254740993", expected: nil),
        (text: "9007199254740994.0", expected: nil),
        (text: "9007199254740993.0", expected: nil),
        (text: "4503599627370497.5", expected: nil)
    ] as [(text: String, expected: Int64?)])
    func classifierLoadFrameReadsWholeNumbers(field: String, row: (text: String, expected: Int64?)) throws {
        let json = field == "inputLimit"
            ? classifierLoadJSON(inputLimit: row.text) : classifierLoadJSON(assetBytes: row.text)
        let pipe = Pipe()
        defer { try? pipe.fileHandleForReading.close(); try? pipe.fileHandleForWriting.close() }
        try writeFrame(json, to: pipe.fileHandleForWriting)
        do {
            let request = try #require(try MootAIProtocol.read(
                MootAIProtocol.Request.self, from: pipe.fileHandleForReading))
            let descriptor = try #require(request.classifierLoad).descriptor
            let asset = try #require(descriptor.assets.first)
            #expect((field == "inputLimit" ? Int64(descriptor.inputLimit) : asset.bytes) == row.expected)
        } catch MootAIProtocol.ProtocolError.decode(let reason) {
            #expect(row.expected == nil, "\(field) \(row.text) refused: \(reason)")
        }
    }

    @Test func serveContinuesAfterRefusedClassifierLoad() async throws {
        let input = Pipe()
        let output = Pipe()
        defer {
            try? input.fileHandleForReading.close(); try? input.fileHandleForWriting.close()
            try? output.fileHandleForReading.close(); try? output.fileHandleForWriting.close()
        }
        let decoded = try JSONDecoder().decode(MootAIProtocol.Request.self, from: Data(asciiID7.utf8))
        let packageID = try #require(decoded.classifierLoad).descriptor.derivedPackageID()
        let load = asciiID7.replacingOccurrences(of: #""requestId":7"#, with: #""requestId":1"#)
            .replacingOccurrences(of: #""packageID":"p""#, with: #""packageID":"\#(packageID)""#)
        let serving = Task {
            try await CoreAIClassifierWorkerLoop.serve(input: input.fileHandleForReading,
                output: output.fileHandleForWriting, load: { _, _ in FrameBackend() }, placements: ModelPlacements())
        }
        let writer = input.fileHandleForWriting
        let writing = Task.detached {
            try writeFrame(load, to: writer)
            try writeFrame(refusedFixture.replacingOccurrences(of: #""requestId":1"#, with: #""requestId":2"#), to: writer)
            try writeFrame(refusedFixture.replacingOccurrences(of: #""requestId":1"#, with: #""requestId":4"#)
                .replacingOccurrences(of: #""protocolVersion":6"#, with: #""protocolVersion":5"#), to: writer)
            try writeFrame(refusedFixture.replacingOccurrences(of: #""requestId":1"#, with: #""requestId":5"#)
                .replacingOccurrences(of: #""estimatedPeakBytes":1}}}"#,
                                      with: #""estimatedPeakBytes":1}},"classifierUnload":{"packageId":"p"}}"#), to: writer)
            try writeFrame(refusedFixture.replacingOccurrences(of: #""requestId":1"#, with: #""requestId":6"#)
                .replacingOccurrences(of: #""packageID":"p""#, with: #""packageID":"\#(packageID)""#), to: writer)
            try writeFrame(#"""
            {"protocolVersion":6,"requestId":3,"classify":{"packageId":"\#(packageID)","text":"hello","labels":[{"id":"a","text":"A"}],"multiLabel":false,"taskRecipe":"r","limit":1,"deadlineUnixMilliseconds":4102444800000}}
            """#, to: writer)
            try writer.close()
        }
        let first = try #require(try MootAIProtocol.read(MootAIProtocol.Response.self, from: output.fileHandleForReading))
        let second = try #require(try MootAIProtocol.read(MootAIProtocol.Response.self, from: output.fileHandleForReading))
        let third = try #require(try MootAIProtocol.read(MootAIProtocol.Response.self, from: output.fileHandleForReading))
        let fourth = try #require(try MootAIProtocol.read(MootAIProtocol.Response.self, from: output.fileHandleForReading))
        let fifth = try #require(try MootAIProtocol.read(MootAIProtocol.Response.self, from: output.fileHandleForReading))
        let sixth = try #require(try MootAIProtocol.read(MootAIProtocol.Response.self, from: output.fileHandleForReading))
        try await writing.value
        try await serving.value
        #expect(first.requestID == 1)
        #expect(first.acknowledgedPackageID == packageID)
        #expect(second.requestID == 2)
        #expect(second.error == "unsupportedPackage")
        #expect(second.runtimeFailure == "unsupportedPackage")
        #expect(second.errorCode == nil)
        #expect(third.requestID == 4)
        #expect(third.error == "unsupported classifier worker protocol 5")
        #expect(third.runtimeFailure == nil)
        #expect(third.errorCode == nil)
        #expect(fourth.requestID == 5)
        #expect(fourth.error == "classifier worker request must select exactly one operation")
        #expect(fourth.runtimeFailure == nil)
        #expect(fourth.errorCode == nil)
        #expect(fifth.requestID == 6)
        #expect(fifth.acknowledgedPackageID == nil)
        #expect(fifth.runtimeFailure == "unsupportedPackage")
        #expect(fifth.error == "unsupportedPackage")
        #expect(sixth.requestID == 3)
        #expect(sixth.classification?.scores == [MootAIProtocol.ClassifierScore(labelID: "a", value: 0.5)])
        #expect(sixth.error == nil)
    }
}
