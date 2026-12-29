import Foundation
import FactExtractionKit
import ModelRuntimeKit

public struct ArcticMemberManifest: Decodable, Sendable {
    public static let architectureName = "arctic-finder-member-v1"
    public static let fileName = GliclassMemberManifest.fileName
    public let schemaVersion: Int
    public let architecture: String
    public let heads: [String: ArcticSelectorManifest.Head]
    public let headHiddenSize: Int
    public let temperature: Double
    public let sequenceLengths: [Int]
    public let output: ArcticMemberOutput?
    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version", architecture, heads, headHiddenSize = "head_hidden_size", temperature
        case sequenceLengths = "sequence_lengths", output
    }

    public init(from decoder: Decoder) throws {
        let values = try decoder.container(keyedBy: CodingKeys.self)
        schemaVersion = try values.decode(Int.self, forKey: .schemaVersion)
        architecture = try values.decode(String.self, forKey: .architecture)
        heads = try values.decode([String: ArcticSelectorManifest.Head].self, forKey: .heads)
        headHiddenSize = try values.decode(Int.self, forKey: .headHiddenSize)
        temperature = try values.decode(Double.self, forKey: .temperature)
        sequenceLengths = schemaVersion == 1 ? [512] : try values.decode([Int].self, forKey: .sequenceLengths)
        output = try values.decodeIfPresent(ArcticMemberOutput.self, forKey: .output)
    }

    /// Reads and validates `directory/member_manifest.json`.
    ///
    /// - Throws: `FactExtractionError.invalidRequest` ("invalid Arctic finder
    ///   member") when the file is unreadable or any rule fails.
    public init(directory: URL) throws {
        let refusal = FactExtractionError.invalidRequest("invalid Arctic finder member")
        do {
            let bytes = try Data(contentsOf: directory.appendingPathComponent(Self.fileName))
            self = try JSONDecoder().decode(Self.self, from: bytes)
            if schemaVersion == 2 {
                // JSONDecoder accepts integral floats as Int; the member's size list requires literal integers.
                guard let object = try JSONSerialization.jsonObject(with: bytes) as? [String: Any],
                      let lengths = object["sequence_lengths"] as? [NSNumber],
                      lengths.allSatisfy({ JSONIntegerLiteral.int64($0) != nil }) else { throw refusal }
            }
        } catch { throw refusal }
        guard [1, 2].contains(schemaVersion), !sequenceLengths.isEmpty,
              sequenceLengths.allSatisfy({ $0 >= 3 }),
              zip(sequenceLengths, sequenceLengths.dropFirst()).allSatisfy({ $0 < $1 }),
              architecture == Self.architectureName, Array(heads.keys) == ["categories"],
              let head = heads["categories"], head.kind == "multilabel", !head.labels.isEmpty,
              Set(head.labels).count == head.labels.count, head.labels.allSatisfy({ !$0.isEmpty }),
              headHiddenSize >= 1, temperature.isFinite, temperature > 0
        else { throw refusal }
    }

    /// The categories head's labels, in head order.
    public var labels: [String] { heads["categories"]!.labels }
    /// The runtime labels: `categories/<label>` ids, as the backend names them.
    public var routingLabels: [RuntimeLabel] { labels.map { .init(id: "categories/" + $0, text: $0) } }
}
