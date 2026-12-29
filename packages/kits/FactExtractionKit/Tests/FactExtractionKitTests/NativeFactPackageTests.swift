#if os(macOS)
@testable import FactExtractionKitProviders
import Foundation
import Testing

struct NativeFactPackageTests {
    @Test func tinyManifestDoesNotRequireAClassifierAndRejectsRetiredEngines() throws {
        let tiny = #"{"version":1,"extractorAsset":"/tiny.aimodel","extractorTokenizer":"/tokenizer.json","extractorRevision":"63e2e80c804d9c97f3f19a4aa25613e7beca83c9"}"#
        let decoded=try JSONDecoder().decode(NativeFactPackage.self,from:Data(tiny.utf8))
        #expect(decoded.mode=="all")
        for engine in ["nuextract2","nuextract3"] {
            let raw=tiny.replacingOccurrences(of:"{",with:"{\"engine\":\"\(engine)\",",options:[],range:tiny.startIndex..<tiny.index(after:tiny.startIndex))
            #expect(throws:(any Error).self) {try JSONDecoder().decode(NativeFactPackage.self,from:Data(raw.utf8))}
        }
    }
}
#endif
