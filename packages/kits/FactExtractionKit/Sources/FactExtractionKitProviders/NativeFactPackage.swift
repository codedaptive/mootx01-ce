#if os(macOS)
import FactExtractionKit
import Foundation

struct NativeFactPackage: Codable, Sendable {
    let version: Int
    let extractorAsset: String
    let extractorTokenizer: String
    let extractorRevision: String
    let mode: String
    private enum CodingKeys: String, CodingKey { case version, engine, extractorAsset, extractorTokenizer, extractorRevision, mode }
    init(from decoder: any Decoder) throws {
        let c=try decoder.container(keyedBy:CodingKeys.self)
        version=try c.decodeIfPresent(Int.self,forKey:.version) ?? 1
        let engine=try c.decodeIfPresent(String.self,forKey:.engine)
        guard engine == nil || engine == "tiny" else { throw FactExtractionError.invalidRequest("unsupported extractor engine") }
        extractorAsset=try c.decode(String.self,forKey:.extractorAsset)
        extractorTokenizer=try c.decode(String.self,forKey:.extractorTokenizer)
        extractorRevision=try c.decode(String.self,forKey:.extractorRevision)
        mode=try c.decodeIfPresent(String.self,forKey:.mode) ?? "all"
    }
    func encode(to encoder:any Encoder) throws {
        var c=encoder.container(keyedBy:CodingKeys.self)
        try c.encode(version,forKey:.version);try c.encode("tiny",forKey:.engine)
        try c.encode(extractorAsset,forKey:.extractorAsset);try c.encode(extractorTokenizer,forKey:.extractorTokenizer)
        try c.encode(extractorRevision,forKey:.extractorRevision);try c.encode(mode,forKey:.mode)
    }
    func validate() throws {
        guard version == 1, mode == "all", extractorRevision == "63e2e80c804d9c97f3f19a4aa25613e7beca83c9" else {
            throw FactExtractionError.invalidRequest("unsupported Tiny package or retired classifier routing mode")
        }
        for path in [extractorAsset,extractorTokenizer] {
            guard path.hasPrefix("/"),FileManager.default.isReadableFile(atPath:path) else { throw FactExtractionError.unavailable("native Tiny file unavailable: \(path)") }
        }
    }
}
#endif
