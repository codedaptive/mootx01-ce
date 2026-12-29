// CommunityDetection+Canonicalize.swift
//
// Label canonicalization of `CommunityDetection` (CommunityDetection.swift).

import Foundation
import IntellectusLib

extension CommunityDetection {
    /// Renumber labels so that the first node has label 0, the
    /// next distinct label encountered is 1, and so on. This
    /// makes the output stable across implementations regardless
    /// of the original integer labels used internally.
    public static func canonicalize(_ labels: [Int]) -> [Int] {
        var renumber: [Int: Int] = [:]
        var next = 0
        var out = [Int](repeating: 0, count: labels.count)
        for (i, lab) in labels.enumerated() {
            if let r = renumber[lab] {
                out[i] = r
            } else {
                renumber[lab] = next
                out[i] = next
                next += 1
            }
        }
        return out
    }
}
