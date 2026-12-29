import FactExtractionKit
import Foundation

#if os(macOS) && canImport(CoreAI)

extension ArcticMemberTokenizer {
    /// The member's one tokenizer file.
    public enum File: Equatable, Sendable {
        /// `vocab.txt`: a WordPiece vocabulary.
        case vocabTxt
        /// `tokenizer.json`: the pinned XLM-R Unigram asset `LLMLinguaXLMTokenizer` reads.
        case tokenizerJSON

        /// The file's name in the member folder.
        public var name: String {
            switch self {
            case .vocabTxt: "vocab.txt"
            case .tokenizerJSON: "tokenizer.json"
            }
        }

        /// The one of the two files `directory` holds.
        ///
        /// - Throws: `FactExtractionError.invalidRequest` ("invalid Arctic finder member") when it holds
        ///   both or neither.
        public static func present(in directory: URL) throws -> File {
            let found = [File.vocabTxt, .tokenizerJSON].filter {
                FileManager.default.fileExists(atPath: directory.appendingPathComponent($0.name).path)
            }
            guard found.count == 1 else { throw FactExtractionError.invalidRequest("invalid Arctic finder member") }
            return found[0]
        }
    }
}
#endif
