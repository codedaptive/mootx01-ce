import FactExtractionKit
import Foundation
import ModelRuntimeKit

public struct GliclassMemberManifest: Decodable, Sendable {
    public static let architectureName = "gliclass-finder-member-v1"
    public static let fileName = "member_manifest.json"
    public let schemaVersion: Int
    public let architecture: String
    public let runtime: String
    public let labels: [String]
    public let maxLabels: Int
    public let sequenceLength: Int
    public let temperature: Double
    public let classTokenPooling: GliclassClassTokenPooling
    public let textFeatures: Bool
    enum CodingKeys: String, CodingKey {
        case schemaVersion = "schema_version", architecture, runtime, labels
        case maxLabels = "max_labels", sequenceLength = "sequence_length", temperature
        case classTokenPooling = "class_token_pooling", textFeatures = "text_features"
    }

    public init(from decoder: any Decoder) throws {
        let container = try decoder.container(keyedBy: CodingKeys.self)
        schemaVersion = try container.decode(Int.self, forKey: .schemaVersion)
        architecture = try container.decode(String.self, forKey: .architecture)
        runtime = try container.decode(String.self, forKey: .runtime)
        labels = try container.decode([String].self, forKey: .labels)
        maxLabels = try container.decode(Int.self, forKey: .maxLabels)
        sequenceLength = try container.decode(Int.self, forKey: .sequenceLength)
        temperature = try container.decode(Double.self, forKey: .temperature)
        classTokenPooling = try container.decode(GliclassClassTokenPooling.self, forKey: .classTokenPooling)
        textFeatures = container.contains(.textFeatures) ? try container.decode(Bool.self, forKey: .textFeatures) : false
    }

    public init(directory: URL, runtime expected: String) throws {
        let refusal = FactExtractionError.invalidRequest("invalid GLiClass finder member")
        do {
            self = try JSONDecoder().decode(Self.self, from: Data(contentsOf: directory.appendingPathComponent(Self.fileName)))
        } catch { throw refusal }
        guard schemaVersion == 2, architecture == Self.architectureName, runtime == expected,
              !labels.isEmpty, zip(labels, labels.dropFirst()).allSatisfy({ $0 < $1 }),
              maxLabels == labels.count, sequenceLength > 0, temperature.isFinite, temperature > 0
        else { throw refusal }
    }

    public var shape: GliclassRuntimeShape {
        GliclassRuntimeShape(labelCapacity: maxLabels, sequenceLength: sequenceLength, temperature: temperature, classTokenPooling: classTokenPooling)
    }
}
