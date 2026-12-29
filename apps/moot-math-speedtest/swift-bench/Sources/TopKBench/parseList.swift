// TopKBench/parseList.swift
//
// Parses a --n or --k list.

import Foundation
import BenchPaths
import Harness
import GeniusLocusReference
import SubstrateTypes

/// Parses comma-separated non-negative integers, matching Rust's `parse_list`.
/// Returns `nil` for an empty list or an empty, negative, or non-integer element.
/// The `hasPrefix("-")` guard rejects `"-0"`: Swift's `Int("-0")` is 0 and
/// passes `v >= 0`, but Rust's `usize` parser rejects it.
func parseList(_ s: String) -> [Int]? {
    var out: [Int] = []
    for part in s.split(separator: ",", omittingEmptySubsequences: false) {
        let trimmed = part.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.hasPrefix("-"), let v = Int(trimmed), v >= 0 else {
            return nil
        }
        out.append(v)
    }
    return out.isEmpty ? nil : out
}
