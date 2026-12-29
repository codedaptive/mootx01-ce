// FDC+LabelSet.swift
//
// The FDC label catalog for lattice scoring.

import CryptoKit
import Foundation

public extension FDC {
    /// Deterministic label catalog over the pinned FDC frame. Depth selects
    /// integer-head resolution; language is explicit because the current frame
    /// has English descriptions only.
    static func labelSet(depth: Int, language: String) -> LatticeLabelCatalog? {
        guard (1...3).contains(depth), language == "en",
              let url = Bundle.module.url(forResource: "FDCFrame", withExtension: "json"),
              let bytes = try? Data(contentsOf: url),
              let frame = try? JSONDecoder().decode(FDCFrame.self, from: bytes) else { return nil }
        let labels = frame.codes.compactMap { entry -> LatticeLabel? in
            let code = entry.code
            guard code.utf8.count == 3, code.allSatisfy({ $0.isASCII && $0.isNumber }),
                  code != "000", !entry.label.isEmpty else { return nil }
            if depth == 1 && !code.hasSuffix("00") { return nil }
            if depth == 2 && !code.hasSuffix("0") { return nil }
            return LatticeLabel(code: code, labelID: "fdc:\(code)",
                descriptiveText: entry.label, hierarchyPath: frame.ancestors(of: code) + [code])
        }
        let digest = SHA256.hash(data: bytes).map { String(format: "%02x", $0) }.joined()
        return LatticeLabelCatalog(catalogID: "fdc:\(frame.frameVersion):d\(depth):en:\(digest)",
            latticeDigest: digest, language: language, depth: depth, labels: labels)
    }
}
