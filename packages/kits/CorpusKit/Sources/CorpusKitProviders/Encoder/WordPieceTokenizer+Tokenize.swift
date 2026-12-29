// WordPieceTokenizer+Tokenize.swift
//
// The single-text and pair (cross-encoder) token sequences of
// `WordPieceTokenizer`, with their truncation.

import Foundation
import CorpusKit

extension WordPieceTokenizer {

    /// `[CLS]` + word pieces + `[SEP]`, truncated so the whole sequence is at
    /// most `maxTokens` ids (`[SEP]` always survives truncation).
    public func tokenize(_ text: String) -> [Int32] {
        let budget = max(0, maxTokens - 2)
        var ids: [Int32] = [classTokenID]
        ids.reserveCapacity(min(maxTokens, 64))
        var used = 0
        outer: for word in Self.basicTokens(text) {
            for id in wordPieces(word) {
                if used >= budget { break outer }
                ids.append(id)
                used += 1
            }
        }
        ids.append(separatorTokenID)
        return ids
    }

    /// `[CLS]` + query pieces + `[SEP]` + span pieces + `[SEP]`, with
    /// segment ids, truncated longest-first so the whole pair is at most
    /// `maxTokens` ids.
    ///
    /// Longest-first is the reference `truncation="longest_first"`: while
    /// the two piece lists together exceed `maxTokens - 3`, drop the last
    /// piece of the LONGER list; on a tie drop from the query (the first
    /// sequence). Pinned against the reference tokenizer in
    /// `PairTokenizerTests`.
    public func tokenizePair(_ query: String, _ span: String) -> PairTokens {
        let budget = max(0, maxTokens - 3)
        var q = Self.basicTokens(query).flatMap(wordPieces)
        var s = Self.basicTokens(span).flatMap(wordPieces)
        while q.count + s.count > budget {
            if s.count > q.count {
                s.removeLast()
            } else {
                q.removeLast()
            }
        }
        var ids: [Int32] = [classTokenID]
        ids.reserveCapacity(q.count + s.count + 3)
        ids += q
        ids.append(separatorTokenID)
        ids += s
        ids.append(separatorTokenID)
        let tokenTypeIDs = [Int32](repeating: 0, count: q.count + 2) + [Int32](repeating: 1, count: s.count + 1)
        return PairTokens(ids: ids, tokenTypeIDs: tokenTypeIDs)
    }
}
