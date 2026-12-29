// Tokenizer+Defaults.swift
//
// The default `Tokenizer.keywordTokens`.

public extension Tokenizer {
    /// Default keyword tokenization — delegates to `defaultKeywordTokens` so
    /// there is exactly one tokenizer definition in the module.
    func keywordTokens(_ text: String) -> [String] {
        defaultKeywordTokens(text)
    }
}
