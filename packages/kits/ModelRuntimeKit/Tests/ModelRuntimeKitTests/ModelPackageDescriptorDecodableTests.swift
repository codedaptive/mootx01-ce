import Foundation
import Testing
import ModelRuntimeKit

@Suite("ModelPackageDescriptor decoding")
struct ModelPackageDescriptorDecodableTests {
    @Test(arguments: [
        (name: "kinds ASCII first", kinds: #"["K","\u212A"]"#, languages: #"["en"]"#, accepted: false),
        (name: "kinds Kelvin first", kinds: #"["\u212A","K"]"#, languages: #"["en"]"#, accepted: false),
        (name: "languages ASCII first", kinds: #"["K"]"#, languages: #"["K","\u212A"]"#, accepted: false),
        (name: "languages Kelvin first", kinds: #"["K"]"#, languages: #"["\u212A","K"]"#, accepted: false),
        (name: "cross-field Kelvin", kinds: #"["K"]"#, languages: #"["\u212A"]"#, accepted: false),
        (name: "ASCII accepted", kinds: #"["K","classify"]"#, languages: #"["en","fr"]"#, accepted: true)
    ])
    func decodeDescriptor(row: (name: String, kinds: String, languages: String, accepted: Bool)) throws {
        let json = #"""
        {"packageID":"p","checkpointRevision":"r","assets":[],"tokenizerHash":"","architecture":"arch","precision":"fp16","backendABI":"abi","adapterVersion":"a","supportedTaskKinds":\#(row.kinds),"languages":\#(row.languages),"inputLimit":8,"outputLimit":0,"installedBytes":0,"estimatedPeakBytes":1}
        """#
        if !row.accepted {
            do {
                _ = try JSONDecoder().decode(ModelPackageDescriptor.self, from: Data(json.utf8))
                Issue.record("Expected unsupportedPackage for \(row.name)")
            } catch {
                #expect(error as? RuntimeFailure == .unsupportedPackage)
                #expect(String(describing: error) == "unsupportedPackage")
            }
            return
        }
        let decoded = try JSONDecoder().decode(ModelPackageDescriptor.self, from: Data(json.utf8))
        #expect(decoded.supportedTaskKinds == ["K", "classify"])
        #expect(decoded.languages == ["en", "fr"])
        let package = ModelPackageDescriptor(
            packageID: try decoded.derivedPackageID(), checkpointRevision: decoded.checkpointRevision,
            assets: decoded.assets, tokenizerHash: decoded.tokenizerHash, architecture: decoded.architecture,
            precision: decoded.precision, backendABI: decoded.backendABI, adapterVersion: decoded.adapterVersion,
            supportedTaskKinds: decoded.supportedTaskKinds, languages: decoded.languages,
            inputLimit: decoded.inputLimit, outputLimit: decoded.outputLimit,
            installedBytes: decoded.installedBytes, estimatedPeakBytes: decoded.estimatedPeakBytes
        )
        try package.validateIdentity()
    }

    @Test(arguments: ["inputLimit", "outputLimit"], [
        (text: "3", expected: 3),
        (text: "3.0", expected: 3),
        (text: "3e0", expected: 3),
        (text: "-0.0", expected: 0),
        (text: "3.5", expected: nil),
        (text: "-1", expected: nil),
        (text: "9007199254740992", expected: 9_007_199_254_740_992),
        (text: "9007199254740992.0", expected: 9_007_199_254_740_992),
        (text: "9007199254740993", expected: nil),
        (text: "9007199254740994.0", expected: nil),
        (text: "9007199254740993.0", expected: nil),
        (text: "4503599627370497.5", expected: nil),
        (text: "9223372036854775807", expected: nil),
        (text: "1e19", expected: nil)
    ] as [(text: String, expected: Int?)])
    func decodeLimitField(field: String, row: (text: String, expected: Int?)) throws {
        let json = descriptorJSON(field: field, text: row.text)
        guard let expected = row.expected else {
            let error = #expect(throws: DecodingError.self) {
                try ModelPackageDescriptor.decodeJSON(json)
            }
            if row.text == "-1" {
                guard case .dataCorrupted(let context)? = error else {
                    Issue.record("Expected dataCorrupted for \(field), got \(String(describing: error))")
                    return
                }
                #expect(context.codingPath.last?.stringValue == field)
            }
            return
        }
        let decoded = try ModelPackageDescriptor.decodeJSON(json)
        let limits = ["inputLimit": decoded.inputLimit, "outputLimit": decoded.outputLimit]
        #expect(limits[field] == expected)
    }

    @Test(arguments: ["installedBytes", "estimatedPeakBytes", "assetBytes"], [
        (text: "3", expected: 3),
        (text: "3.0", expected: 3),
        (text: "3e0", expected: 3),
        (text: "-0.0", expected: 0),
        (text: "3.5", expected: nil),
        (text: "-1", expected: -1),
        (text: "9007199254740992", expected: 9_007_199_254_740_992),
        (text: "-9007199254740992", expected: -9_007_199_254_740_992),
        (text: "9007199254740992.0", expected: 9_007_199_254_740_992),
        (text: "-9007199254740992.0", expected: -9_007_199_254_740_992),
        (text: "9007199254740993", expected: nil),
        (text: "-9007199254740993", expected: nil),
        (text: "9007199254740994.0", expected: nil),
        (text: "9007199254740993.0", expected: nil),
        (text: "4503599627370497.5", expected: nil),
        (text: "9223372036854775808", expected: nil)
    ] as [(text: String, expected: Int64?)])
    func decodeByteField(field: String, row: (text: String, expected: Int64?)) throws {
        let json = descriptorJSON(field: field, text: row.text)
        guard let expected = row.expected else {
            #expect(throws: DecodingError.self) {
                try ModelPackageDescriptor.decodeJSON(json)
            }
            return
        }
        let decoded = try ModelPackageDescriptor.decodeJSON(json)
        let byteCounts = [
            "installedBytes": decoded.installedBytes,
            "estimatedPeakBytes": decoded.estimatedPeakBytes,
            "assetBytes": try #require(decoded.assets.first).bytes
        ]
        #expect(byteCounts[field] == expected)
    }

    @Test(arguments: ["inputLimit", "outputLimit", "installedBytes", "estimatedPeakBytes", "assetBytes"])
    func directDecodeChecksRange(field: String) throws {
        let decoded = try JSONDecoder().decode(
            ModelPackageDescriptor.self, from: descriptorJSON(field: field, text: "9007199254740992"))
        let values = [
            "inputLimit": Int64(decoded.inputLimit), "outputLimit": Int64(decoded.outputLimit),
            "installedBytes": decoded.installedBytes, "estimatedPeakBytes": decoded.estimatedPeakBytes,
            "assetBytes": try #require(decoded.assets.first).bytes
        ]
        #expect(values[field] == 9_007_199_254_740_992)

        let error = #expect(throws: DecodingError.self) {
            try JSONDecoder().decode(
                ModelPackageDescriptor.self, from: descriptorJSON(field: field, text: "9007199254740993"))
        }
        guard case .dataCorrupted(let context)? = error else {
            Issue.record("Expected dataCorrupted for \(field), got \(String(describing: error))")
            return
        }
        #expect(context.codingPath.last?.stringValue == (field == "assetBytes" ? "bytes" : field))
    }

    @Test func decodeJSONChecksASCIIBeforeNegativeLimit() {
        #expect(throws: RuntimeFailure.unsupportedPackage) {
            try ModelPackageDescriptor.decodeJSON(
                descriptorJSON(field: "inputLimit", text: "-1", languages: #"["\u212A"]"#))
        }
    }

    @Test(arguments: [
        (members: #""inputLimi\u0074":8"#, expected: 8),
        (members: #""inputLimi\u0074":9007199254740993.0"#, expected: nil),
        (members: #""inputLimit":9007199254740993.0,"inputLimit":8"#, expected: nil),
        (members: #""inputLimit":8,"inputLimit":9007199254740993.0"#, expected: nil)
    ] as [(members: String, expected: Int?)])
    func decodeJSONJudgesEveryOccurrence(row: (members: String, expected: Int?)) throws {
        let json = String(decoding: descriptorJSON(field: "inputLimit", text: "8"), as: UTF8.self)
            .replacingOccurrences(of: #""inputLimit":8"#, with: row.members)
        if let expected = row.expected {
            #expect(try ModelPackageDescriptor.decodeJSON(Data(json.utf8)).inputLimit == expected)
            return
        }
        let error = #expect(throws: DecodingError.self) {
            try ModelPackageDescriptor.decodeJSON(Data(json.utf8))
        }
        guard case .dataCorrupted(let context)? = error else {
            Issue.record("Expected dataCorrupted for \(row.members), got \(String(describing: error))")
            return
        }
        #expect(context.codingPath.last?.stringValue == "inputLimit")
    }

    private func descriptorJSON(field: String, text: String, languages: String = #"["en"]"#) -> Data {
        var numbers = [
            "inputLimit": "8", "outputLimit": "7", "installedBytes": "6", "estimatedPeakBytes": "5", "assetBytes": "4"
        ]
        numbers[field] = text
        return Data(#"""
        {"packageID":"p","checkpointRevision":"r","assets":[{"name":"n","path":"/m/n","sha256":"\#(String(repeating: "a", count: 64))","bytes":\#(numbers["assetBytes"]!)}],"tokenizerHash":"","architecture":"arch","precision":"fp16","backendABI":"abi","adapterVersion":"a","supportedTaskKinds":["classify"],"languages":\#(languages),"inputLimit":\#(numbers["inputLimit"]!),"outputLimit":\#(numbers["outputLimit"]!),"installedBytes":\#(numbers["installedBytes"]!),"estimatedPeakBytes":\#(numbers["estimatedPeakBytes"]!)}
        """#.utf8)
    }
}
