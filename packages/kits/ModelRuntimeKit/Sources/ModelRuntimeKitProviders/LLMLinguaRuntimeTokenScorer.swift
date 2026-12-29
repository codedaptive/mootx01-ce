// Kept whole past 150 lines: its members use the scorer's private state.
import ContextDistillLib
import Foundation
import ModelRuntimeKit

public struct LLMLinguaRuntimeTokenScorer: TokenScorer {
    public let packageID: String
    private let manager: ModelRuntimeManager
    private let descriptor: ModelPackageDescriptor
    private let bert: LLMLinguaWordPiece?
    private let xlm: LLMLinguaXLMTokenizer?
    private let ownerID: String
    private let wordBudgetCounter: (@Sendable (String) throws -> Int)?
    /// Creates the scorer for `descriptor`, loading the tokenizer at `vocabularyURL` for the descriptor's
    /// architecture: the mBERT vocabulary for `llmlingua2-mbert-coreai` (`LLMLinguaWordPiece`), or the
    /// XLM-R tokenizer JSON for `llmlingua2-xlmr-coreai` (`LLMLinguaXLMTokenizer`). Any other architecture
    /// throws `RuntimeFailure.unsupportedPackage`, and tokenizer load errors are thrown unchanged. No budget
    /// counter is supplied, so `countBudgetTokens(_:)` and `scoreLLMLingua(_:)` throw
    /// `RuntimeFailure.unsupportedPackage`. Init does not call the manager; `score(_:)` uses it per request.
    public init(manager: ModelRuntimeManager, descriptor: ModelPackageDescriptor,
                vocabularyURL: URL, ownerID: String) throws {
        try self.init(manager: manager, descriptor: descriptor, tokenizerURL: vocabularyURL, ownerID: ownerID)
    }
    /// An exact cl100k_base counter enables Microsoft's word-weighted selection ABI.
    public init(manager: ModelRuntimeManager, descriptor: ModelPackageDescriptor,
                tokenizerURL: URL, ownerID: String,
                wordBudgetCounter: (@Sendable (String) throws -> Int)? = nil) throws {
        self.manager = manager; self.descriptor = descriptor
        switch descriptor.architecture {
        case "llmlingua2-mbert-coreai": bert = try LLMLinguaWordPiece(vocabularyURL: tokenizerURL); xlm = nil
        case "llmlingua2-xlmr-coreai": bert = nil; xlm = try LLMLinguaXLMTokenizer(tokenizerURL: tokenizerURL)
        default: throw RuntimeFailure.unsupportedPackage
        }
        self.packageID = descriptor.packageID; self.ownerID = ownerID
        self.wordBudgetCounter = wordBudgetCounter
    }
    private struct Word {
        var span: EvidenceSpan
        var text: String
        var probabilities: [Double]
        let chunk: Int
        var mean: Double { probabilities.reduce(0, +) / Double(probabilities.count) }
    }
    private func infer(_ request: TokenScoreRequest) async throws -> [Word] {
        guard descriptor.supportedTaskKinds.contains("token-scoring") else { throw RuntimeFailure.unsupportedPackage }
        func tokenize(_ text: String, aliases: [String: Int32] = [:]) throws -> (ids: [Int32], spans: [EvidenceSpan], tokens: [String]) {
            if let bert { return try bert.encodeDetailed(text, addedTokens: aliases) }
            if let xlm { return try xlm.encode(text, addedTokens: aliases) }
            throw RuntimeFailure.unsupportedPackage
        }
        // [NEW0]...[NEW99] are reserved for protected-form aliases. Source that already contains one
        // would collide with an alias, so it is refused.
        guard !(0..<100).contains(where: { request.text.contains("[NEW\($0)]") }) else {
            throw RuntimeFailure.inferenceFailed
        }
        let forces = try LLMLinguaProtection.forceTokens(request.text)
        var aliases: [String: Int32] = [:], originals: [String: String] = [:]
        let originalScalars = Array(request.text.unicodeScalars)
        var transformed = originalScalars
        var starts = Array(originalScalars.indices), ends = originalScalars.indices.map { $0 + 1 }
        // `LLMLinguaProtection.forceTokens` returns at most 100 forms, or throws. Alias "[NEW<index>]" takes
        // id base + index, where base is the expected base vocabulary (119547 mBERT, 250002 XLM-R). The index
        // is the form's position in `forces`, so a form that is already one token gets no alias and its index is unused.
        for (index, form) in forces.enumerated() where try tokenize(form).tokens.count != 1 {
            let alias = "[NEW\(index)]"
            aliases[alias] = Int32((bert != nil ? 119547 : 250002) + index)
            originals[alias] = form
            let needle = Array(form.unicodeScalars), replacement = Array(alias.unicodeScalars)
            var cursor = 0
            while cursor + needle.count <= transformed.count {
                if Array(transformed[cursor..<cursor + needle.count]) == needle {
                    let a = starts[cursor], b = ends[cursor + needle.count - 1]
                    transformed.replaceSubrange(cursor..<cursor + needle.count, with: replacement)
                    starts.replaceSubrange(cursor..<cursor + needle.count, with: Array(repeating: a, count: replacement.count))
                    ends.replaceSubrange(cursor..<cursor + needle.count, with: Array(repeating: b, count: replacement.count))
                    cursor += replacement.count
                } else { cursor += 1 }
            }
        }
        let rawEncoded = try tokenize(String(String.UnicodeScalarView(transformed)), aliases: aliases)
        var originalBytes = [0]
        for scalar in originalScalars { originalBytes.append(originalBytes.last! + scalar.utf8.count) }
        let mapped = try rawEncoded.spans.map { span -> EvidenceSpan in
            guard span.startScalar >= 0, span.endScalar > span.startScalar, span.endScalar <= starts.count else {
                throw RuntimeFailure.inferenceFailed
            }
            let a = starts[span.startScalar], b = ends[span.endScalar - 1]
            return .init(startScalar: a, endScalar: b, startUTF8Byte: originalBytes[a], endUTF8Byte: originalBytes[b])
        }
        let encoded = (ids: rawEncoded.ids, spans: mapped, tokens: rawEncoded.tokens)
        guard encoded.ids.count == encoded.spans.count + 2, encoded.tokens.count == encoded.spans.count else {
            throw RuntimeFailure.inferenceFailed
        }
        guard !encoded.spans.isEmpty else { return [] }
        let baseSpecials: Set<Int32> = bert != nil ? [0, 100, 101, 102, 103] : [0, 1, 2, 3, 250001]
        // Upstream skips base specials, which would lose literal source or unknown words.
        // Refuse that input so the declared lossless fallback can retain it.
        guard !encoded.ids.dropFirst().dropLast().contains(where: baseSpecials.contains) else {
            throw RuntimeFailure.inferenceFailed
        }
        try await manager.register(descriptor: descriptor)
        let lease = try await manager.reserve(request: .init(ownerID: ownerID,
            packageID: packageID, priority: .foreground, requestBytes: 0, deadline: request.deadline))
        do {
            let session = try await manager.session(packageID: packageID, reservation: lease)
            var words: [Word] = [], start = 0, chunk = 0
            let punctuation = Set("!\"#$%&'()*+,-./:;<=>?@[\\]^_`{|}~".map(String.init))
            let endings = Set([".", "\n"] + originals.compactMap { $0.value == "\n" ? $0.key : nil })
            while start < encoded.spans.count {
                try Task.checkCancellation()
                guard Date() < request.deadline else { throw RuntimeFailure.inferenceFailed }
                var end: Int
                if start + 510 > encoded.spans.count - 1 { end = encoded.spans.count }
                else {
                    var last = start + 510
                    for candidate in stride(from: last, through: start + 1, by: -1) {
                        if endings.contains(encoded.tokens[candidate]) { last = candidate; break }
                    }
                    end = last + 1
                }
                let chunkIDs = Array(encoded.ids[(start + 1)...end])
                let decoded = LLMLinguaSelection.decode(tokens: Array(encoded.tokens[start..<end]),
                    family: bert != nil ? .wordPiece : .sentencePiece)
                let retokenized = try tokenize(decoded, aliases: aliases)
                guard Array(retokenized.ids.dropFirst().dropLast()) == chunkIDs else {
                    // Token-changing decode/reencode boundaries cannot reuse the original
                    // offsets. Retain the complete source through the declared fallback.
                    throw RuntimeFailure.inferenceFailed
                }
                let truncatedEOS = chunkIDs.count == 511
                let ids = [Int32(bert != nil ? 101 : 0)] + chunkIDs
                    + (truncatedEOS ? [] : [Int32(bert != nil ? 102 : 2)])
                let data = try JSONSerialization.data(withJSONObject: ["ids": ids, "truncated_eos": truncatedEOS])
                let output = try await manager.generate(request: .init(requestID: UUID(), renderedInput: data,
                    maximumOutputTokens: 512, deadline: request.deadline), session: session)
                guard output.stopReason == "token-scores",
                      let body = try JSONSerialization.jsonObject(with: output.bytes) as? [String: Any],
                      let values = body["scores"] as? [Double], values.count == ids.count,
                      values.allSatisfy({ $0.isFinite && (0...1).contains($0) }) else { throw RuntimeFailure.inferenceFailed }
                for index in start..<end {
                    let token = encoded.tokens[index], span = encoded.spans[index]
                    let pure = bert != nil ? String(token.drop(while: { $0 == "#" })) : String(token.drop(while: { $0 == "▁" }))
                    let forced = forces.contains(pure) || originals[token] != nil
                    let begins = index == start || forced || (bert != nil ? !token.hasPrefix("##") : token.hasPrefix("▁") || punctuation.contains(token))
                    let restored = originals[token] ?? token
                    // Force protection is applied before the mean, as in Microsoft's digit/force logic.
                    let protected = request.protectedSpans.contains { $0.startScalar < span.endScalar && span.startScalar < $0.endScalar }
                    let hasDigit = restored.unicodeScalars.contains { CharacterSet.decimalDigits.contains($0) }
                    let probability = protected || forced || hasDigit ? 1.0 : values[index - start + 1]
                    if begins {
                        words.append(Word(span: span, text: restored, probabilities: [probability], chunk: chunk))
                    } else {
                        let last = words.count - 1, previous = words[last].span
                        words[last].span = .init(startScalar: previous.startScalar, endScalar: span.endScalar,
                            startUTF8Byte: previous.startUTF8Byte, endUTF8Byte: span.endUTF8Byte)
                        words[last].text += pure
                        words[last].probabilities.append(probability)
                    }
                }
                start = end; chunk += 1
            }
            await manager.release(reservation: lease)
            return words
        } catch {
            await manager.release(reservation: lease)
            throw error
        }
    }
    /// Scores the words of `request.text` with the LLMLingua-2 token classifier, one keep score per word.
    /// A subword that overlaps one of `request.protectedSpans`, belongs to a forced form, or whose text
    /// contains a decimal digit takes probability 1.0; each word's keep score is the mean of its subword
    /// probabilities. Content runs in windows of at most 511 tokens, with one runtime generation per window.
    /// Only a full 511-token candidate searches backward for its last `.` or newline after the first token
    /// and ends after that boundary if found; otherwise it stays intact. A tail of at most 510 tokens is
    /// taken whole. The result holds the words' spans and keep scores in source coordinates, with
    /// `recipeID` `llmlingua2-word-mean-v2`,
    /// `tokenizerID` set to the descriptor's tokenizer hash, and `truncated` false. Text with no content
    /// tokens returns empty arrays with no runtime call. Throws `RuntimeFailure.unsupportedPackage` unless
    /// the descriptor lists `token-scoring`, and `RuntimeFailure.inferenceFailed` when the text already holds
    /// a `[NEW0]`...`[NEW99]` spelling, when content encodes a special-token ID, when a window's decode and
    /// re-encode disagree, when a window's scores do not match its IDs or are not finite values in 0...1,
    /// or when the request deadline has passed before a window. Cancellation throws `CancellationError`,
    /// and manager errors are rethrown unchanged.
    public func score(_ request: TokenScoreRequest) async throws -> TokenScoreResult {
        let words = try await infer(request)
        return .init(packageID: packageID, tokenizerID: descriptor.tokenizerHash,
            recipeID: "llmlingua2-word-mean-v2", coveredSpans: words.map(\.span),
            scores: words.enumerated().map { .init(tokenIndex: $0.offset, span: $0.element.span, keepScore: $0.element.mean) }, truncated: false)
    }
    /// Returns the count of `text` from the `wordBudgetCounter` given at init. It never calls the runtime,
    /// and a successful count is always non-nil. Throws `RuntimeFailure.unsupportedPackage` when no counter
    /// was given; this type does not use the protocol's nil default for that case. Counter errors are
    /// rethrown unchanged.
    public func countBudgetTokens(_ text: String) async throws -> Int? {
        guard let wordBudgetCounter else { throw RuntimeFailure.unsupportedPackage }
        return try wordBudgetCounter(text)
    }
    /// Scores `request` as `score(_:)` does, then counts each word with the `wordBudgetCounter` given at init.
    /// A successful result is never nil. It carries `packageID`, `tokenizerID` and `family` (`wordPiece` for
    /// mBERT, `sentencePiece` for XLM-R), and for each word its `span`, `text`, `keepScore`, `chunkIndex` and
    /// `budgetTokenCount`. A missing counter throws `RuntimeFailure.unsupportedPackage` before any inference,
    /// and a word whose count is not greater than zero throws `RuntimeFailure.inferenceFailed`. Inference
    /// errors are thrown as they are in `score(_:)`.
    public func scoreLLMLingua(_ request: TokenScoreRequest) async throws -> LLMLinguaScoreResult? {
        guard let wordBudgetCounter else { throw RuntimeFailure.unsupportedPackage }
        let words = try await infer(request)
        return try .init(packageID: packageID, tokenizerID: descriptor.tokenizerHash,
            family: bert != nil ? .wordPiece : .sentencePiece, words: words.map { word in
                let count = try wordBudgetCounter(word.text)
                guard count > 0 else { throw RuntimeFailure.inferenceFailed }
                return .init(span: word.span, text: word.text, keepScore: word.mean,
                    chunkIndex: word.chunk, budgetTokenCount: count)
            })
    }
}
