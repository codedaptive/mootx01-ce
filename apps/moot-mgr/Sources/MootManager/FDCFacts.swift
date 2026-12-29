// FDCFacts.swift
//
// The FDC facts the payload builders read.


/// The FDC facts payload builders read, without requiring tests to build the FDC bundle.
/// Production uses `LatticeFDC`; this is the twin of Rust's `FdcFacts` (S-323).
protocol FDCFacts: Sendable {
    /// The heading label for a code, or nil when it is unknown or unavailable.
    func label(for code: String) -> String?
    /// Whether the bundled FDC artifacts loaded.
    var isAvailable: Bool { get }
    /// The bundled FDC signatures version.
    var dataVersion: String { get }
}
