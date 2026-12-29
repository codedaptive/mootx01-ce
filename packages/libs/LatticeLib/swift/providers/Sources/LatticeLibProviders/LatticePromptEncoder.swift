import Foundation
import ModelRuntimeKit

/// Builds the classifier prompt ids exactly as the HF `tokenizer.json` does
/// with `add_special_tokens=True`: `[CLS]`, `<<LABEL>>t1…<<LABEL>>tN<<SEP>>text`,
/// `[SEP]`, with the file's NFC normalizer applied where HF applies it (after
/// the special tokens are split out of the raw text). The shared vector is
/// LatticeLib's `Tests/Conformance/gliclass_prompt_ids_v1.json`; the `lattice-lib-providers`
/// crate is to encode the same file to the same ids.
public struct LatticePromptEncoder: Sendable {
    public static let clsTokenID: Int32 = 50_281
    public static let sepTokenID: Int32 = 50_282
    public static let padTokenID: Int32 = 50_283
    public static let labelTokenID: Int32 = 50_368
    public static let textTokenID: Int32 = 50_369
    private let tokenizer: LatticeTokenizer
    /// - Throws: a `RuntimeFailure` unchanged; any other failure to read the
    ///   tokenizer as `RuntimeFailure.assetMismatch`.
    public init(tokenizerURL: URL) throws {
        do {
            tokenizer = try LatticeTokenizer(tokenizerJSON: tokenizerURL)
        } catch let failure as RuntimeFailure {
            throw failure
        } catch {
            throw RuntimeFailure.assetMismatch
        }
    }
    /// Prompt ids, specials included.
    public func ids(labels: [String], text: String) -> [Int32] {
        let prompt = labels.map { "<<LABEL>>" + $0 }.joined() + "<<SEP>>" + text
        return [Self.clsTokenID] + tokenizer.encode(prompt) + [Self.sepTokenID]
    }
}
