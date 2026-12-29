import Foundation
import CorpusKit

enum SpanAssetForm: Equatable, Sendable {
    case twoAsset(embed: URL, encode: URL)
    case oneAsset(URL)

    static func fileSets(artifactName: String) -> [[String]] {
        let twoAsset = CoreAITwoAssetNames(artifactName: artifactName)
        return [[twoAsset.embed, twoAsset.encode], [artifactName + ".aimodel"]]
    }

    static func locate(in directory: URL, artifactName: String) throws -> SpanAssetForm {
        let urlSets = fileSets(artifactName: artifactName).map { names in
            names.map { directory.appendingPathComponent($0, isDirectory: true) }
        }
        let complete = urlSets.first { urls in
            urls.allSatisfy { FileManager.default.fileExists(atPath: $0.path) }
        }
        switch complete {
        case let urls? where urls.count == 2:
            return .twoAsset(embed: urls[0], encode: urls[1])
        case let urls?:
            return .oneAsset(urls[0])
        case nil:
            throw EncoderError.modelUnavailable(
                "\(directory.path): no complete span encoder asset set for \(artifactName)")
        }
    }
}
