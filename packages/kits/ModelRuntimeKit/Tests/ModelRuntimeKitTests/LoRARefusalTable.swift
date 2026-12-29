import Foundation
import ModelRuntimeKit

struct LoRARefusalTable: Decodable {
    let schema: String
    let rows: [Row]

    enum Name: String, Decodable, CaseIterable {
        case malformedBaseManifest, missingAdapterID, malformedManifest, baseChecksumMismatch
        case projectionListMismatch, tensorNamesMismatch, shapeMismatch, unsupportedDType, rankMismatch
        case tensorSizeMismatch, malformedTensorFile, adapterNotInstalled, noAdapter, resourceDenied, adapterInputInStep
    }

    struct Row: Decodable {
        let name: Name
        let refusal: LoRARefusal
        let text: String

        private enum Key: String, CodingKey {
            case name = "case", fields, text, reason, package, adapter, expected, found, missing, unexpected
            case tensor, dtype, rank, requestID, input
        }

        init(from decoder: any Decoder) throws {
            let row = try decoder.container(keyedBy: Key.self)
            name = try row.decode(Name.self, forKey: .name)
            text = try row.decode(String.self, forKey: .text)
            let fields = try row.nestedContainer(keyedBy: Key.self, forKey: .fields)
            func string(_ key: Key) throws -> String { try fields.decode(String.self, forKey: key) }
            func strings(_ key: Key) throws -> [String] { try fields.decode([String].self, forKey: key) }
            switch name {
            case .malformedBaseManifest: refusal = try .malformedBaseManifest(reason: string(.reason))
            case .missingAdapterID: refusal = try .missingAdapterID(package: string(.package))
            case .malformedManifest:
                refusal = try .malformedManifest(adapter: string(.adapter), reason: string(.reason))
            case .baseChecksumMismatch:
                refusal = try .baseChecksumMismatch(adapter: string(.adapter), expected: string(.expected), found: string(.found))
            case .projectionListMismatch:
                refusal = try .projectionListMismatch(adapter: string(.adapter), expected: strings(.expected), found: strings(.found))
            case .tensorNamesMismatch:
                refusal = try .tensorNamesMismatch(adapter: string(.adapter), missing: strings(.missing), unexpected: strings(.unexpected))
            case .shapeMismatch:
                refusal = try .shapeMismatch(adapter: string(.adapter), tensor: string(.tensor),
                    expected: fields.decode([Int].self, forKey: .expected), found: fields.decode([Int].self, forKey: .found))
            case .unsupportedDType:
                refusal = try .unsupportedDType(adapter: string(.adapter), tensor: string(.tensor), dtype: string(.dtype))
            case .rankMismatch:
                refusal = try .rankMismatch(adapter: string(.adapter), tensor: string(.tensor), rank: fields.decode(Int.self, forKey: .rank))
            case .tensorSizeMismatch: refusal = try .tensorSizeMismatch(adapter: string(.adapter), tensor: string(.tensor))
            case .malformedTensorFile: refusal = try .malformedTensorFile(adapter: string(.adapter), reason: string(.reason))
            case .adapterNotInstalled: refusal = try .adapterNotInstalled(adapter: string(.adapter))
            case .noAdapter: refusal = try .noAdapter(requestID: fields.decode(UUID.self, forKey: .requestID))
            case .resourceDenied: refusal = try .resourceDenied(adapter: string(.adapter))
            case .adapterInputInStep: refusal = try .adapterInputInStep(input: string(.input))
            }
        }
    }

    static func load() throws -> LoRARefusalTable {
        let url = URL(fileURLWithPath: #filePath).deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("Conformance/lora_refusal_text_v1.json")
        return try JSONDecoder().decode(Self.self, from: Data(contentsOf: url))
    }
}
