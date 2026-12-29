// FDCEntry.swift
//
// One code of the FDC frame (FDCFrame.swift).

import Foundation

/// One FDC code and its label, as stored in `FDCFrame.json`.
public struct FDCEntry: Codable, Equatable, Sendable {
    /// The decimal classification code, e.g. "000", "006", "006.6".
    public let code: String
    /// The heading text carried by this artifact. Maintainer build frames keep
    /// the lossless `fdc.txt` syntax for signature construction; bundled runtime
    /// frames use the corresponding clean user-facing display label.
    public let label: String

    public init(code: String, label: String) {
        self.code = code
        self.label = label
    }
}
