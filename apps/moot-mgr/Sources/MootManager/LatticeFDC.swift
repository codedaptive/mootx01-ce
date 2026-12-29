// LatticeFDC.swift
//
// Production FDC facts from LatticeLib's bundled taxonomy.


import LatticeLib

/// Production FDC facts from LatticeLib's bundled taxonomy.
struct LatticeFDC: FDCFacts {
    /// Resolve a code through the bundled FDC frame, never estate content.
    func label(for code: String) -> String? { FDC.label(for: code) }
    /// Whether LatticeLib loaded the bundled FDC artifacts.
    var isAvailable: Bool { FDC.isAvailable }
    /// The version of LatticeLib's bundled FDC signatures.
    var dataVersion: String { FDC.dataVersion }
}
