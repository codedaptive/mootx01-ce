// HydrationRepresentation.swift
//
// The recall-hydration representation selector.
//
// The selector affects ONLY what text hydrates into results; it never
// affects which results match or how they rank. Every variant is computed
// at read time from the verbatim `content` column: the distilled rendering
// is produced inline by ContextDistillLib (Encoder Rerank contract sheet §9)
// and the tokenized variants run the token-compaction transform. Nothing
// here is stored — these are renderings, not columns.

import ContextDistillLib
import Foundation
import LocusKit
import SubstrateML

/// Which representation of a drawer's text hydrates into a recall result.
/// Raw values are the wire spellings clients use.
public enum HydrationRepresentation: String, Sendable, CaseIterable {
    /// The verbatim `content` column (the default).
    case content
    /// The inline distilled rendering of `content`.
    case distilled
    /// `content` passed through the token-compaction transform at read.
    case contentTokenized = "content_tokenized"
    /// The inline distilled rendering passed through the token-compaction
    /// transform at read.
    case distilledTokenized = "distilled_tokenized"
}
