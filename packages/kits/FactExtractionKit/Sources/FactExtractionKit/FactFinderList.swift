import Foundation

/// The list order the span-list selectors write (the standalone Arctic
/// selector), identical in both ports (Rust: `ordered_findings` in
/// `rust/src/fact_finder.rs`).
public enum FactFinderList {
    /// List order: descending confidence, then template name, then variant
    /// name (none first).
    public static func ordered(_ findings: [FactTemplateFinding]) -> [FactTemplateFinding] {
        findings.sorted {
            if $0.confidence != $1.confidence { return $0.confidence > $1.confidence }
            if $0.template != $1.template { return $0.template < $1.template }
            // As Rust orders `Option<String>`: none before any variant.
            switch ($0.variant, $1.variant) {
            case let (left?, right?): return left < right
            case (nil, _?): return true
            default: return false
            }
        }
    }
}
