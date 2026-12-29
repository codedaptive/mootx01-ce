import CorpusKitProviders
import FactExtractionKit
import Foundation
import ModelRuntimeKit

#if os(macOS) && canImport(CoreAI)
import ModelRuntimeKitProviders

/// An Arctic finder member's own tokenizer, read from the one tokenizer file its folder holds.
public struct ArcticMemberTokenizer: Sendable {
    private enum Reader: Sendable {
        case wordPiece(WordPieceTokenizer)
        case xlmR(LLMLinguaXLMTokenizer)
    }

    /// The literal text of the pinned XLM-R specials (`LLMLinguaXLMTokenizer` keeps its table private).
    private static let xlmRSpecials = ["<s>", "<pad>", "</s>", "<unk>", "<mask>"]

    let file: File
    private let reader: Reader

    /// Loads `directory/file.name`.
    ///
    /// - Throws: for `vocab.txt`, the `WordPieceTokenizer` errors unchanged; for `tokenizer.json`,
    ///   `FactExtractionError.invalidRequest` ("invalid Arctic finder member") on any read, decode or
    ///   pin failure.
    init(directory: URL, file: File, vocabID: String) throws {
        self.file = file
        let url = directory.appendingPathComponent(file.name)
        switch file {
        case .vocabTxt:
            reader = .wordPiece(try WordPieceTokenizer(contentsOf: url, vocabID: vocabID, maxTokens: .max))
        case .tokenizerJSON:
            do { reader = .xlmR(try LLMLinguaXLMTokenizer(tokenizerURL: url)) } catch {
                throw FactExtractionError.invalidRequest("invalid Arctic finder member")
            }
        }
    }

    /// The id padding fills to the graph length.
    var padTokenID: Int32 {
        switch reader {
        case .wordPiece(let tokenizer): tokenizer.padTokenID
        // `<pad>` is id 1 in the XLM-R pin, which `LLMLinguaXLMTokenizer.init` checks before it returns.
        case .xlmR: 1
        }
    }

    /// The span's ids including the start and end specials (`[CLS]`/`[SEP]` or `<s>`/`</s>`).
    ///
    /// - Throws: for `tokenizer.json`, `RuntimeFailure.reservedMarker` when the span holds the literal
    ///   text of a pinned special (compared on Unicode scalars, as `encode` matches them), and
    ///   `RuntimeFailure.inferenceFailed` when `encode` fails. `vocab.txt` never throws.
    func tokenize(_ text: String) throws -> [Int32] {
        switch reader {
        case .wordPiece(let tokenizer):
            return tokenizer.tokenize(text)
        case .xlmR(let tokenizer):
            guard !Self.xlmRSpecials.contains(where: { text.unicodeScalars.contains($0.unicodeScalars) }) else {
                throw RuntimeFailure.reservedMarker
            }
            do { return try tokenizer.encode(text).ids } catch { throw RuntimeFailure.inferenceFailed }
        }
    }
}
#endif
