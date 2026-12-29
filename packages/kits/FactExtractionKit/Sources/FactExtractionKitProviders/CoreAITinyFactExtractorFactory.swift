import FactExtractionKit
import Foundation

#if os(macOS)
public enum CoreAITinyFactExtractorFactory {
    public static func packageLocations(_ packageURL: URL) throws -> (asset: URL, tokenizer: URL, revision: String) {
        let package = try JSONDecoder().decode(NativeFactPackage.self, from: Data(contentsOf: packageURL))
        try package.validate()
        guard package.mode == "all" else {
            throw FactExtractionError.invalidRequest("shared shaped extraction requires extract-all; qualification has its own duty")
        }
        return (URL(fileURLWithPath: package.extractorAsset),
                URL(fileURLWithPath: package.extractorTokenizer), package.extractorRevision)
    }
}
#endif
