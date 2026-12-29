import Foundation

extension ModelPackageDescriptor {
    /// Checks the identity fields without reading any asset file. It requires a non-empty
    /// checkpoint revision, architecture, precision, backend ABI and adapter version; at
    /// least one supported task kind; ASCII-only task kinds and languages; a positive `inputLimit` and `estimatedPeakBytes`;
    /// a non-negative `outputLimit` and `installedBytes`; unique asset names; for each
    /// asset a non-empty name, an absolute path, a digest and a non-negative byte count;
    /// asset bytes that sum to `installedBytes`; an empty or digest `tokenizerHash`; and
    /// `packageID` equal to `derivedPackageID()`.
    ///
    /// - Throws: `RuntimeFailure.unsupportedPackage` when any of these rules fails,
    ///   including an asset byte sum that overflows `Int64`.
    public func validateIdentity() throws {
        var byteTotal: Int64 = 0
        for asset in assets {
            let (sum, overflow) = byteTotal.addingReportingOverflow(asset.bytes)
            guard !overflow else { throw RuntimeFailure.unsupportedPackage }
            byteTotal = sum
        }
        guard !checkpointRevision.isEmpty, !architecture.isEmpty, !precision.isEmpty,
              !backendABI.isEmpty, !adapterVersion.isEmpty, !supportedTaskKinds.isEmpty,
              Self.isASCII(supportedTaskKinds), Self.isASCII(languages),
              inputLimit > 0, outputLimit >= 0, installedBytes >= 0, estimatedPeakBytes > 0,
              assets.count == Set(assets.map { Array($0.name.utf8) }).count,
              assets.allSatisfy({ !$0.name.isEmpty && $0.path.hasPrefix("/") && $0.bytes >= 0 && Self.isDigest($0.sha256) }),
              byteTotal == installedBytes,
              (tokenizerHash.isEmpty || Self.isDigest(tokenizerHash)),
              packageID == (try derivedPackageID()) else { throw RuntimeFailure.unsupportedPackage }
    }

    static func isASCII(_ values: some Sequence<String>) -> Bool {
        values.allSatisfy { $0.utf8.allSatisfy { $0 < 0x80 } }
    }

    private static func isDigest(_ value: String) -> Bool {
        value.count == 64 && value.utf8.allSatisfy { (48...57).contains($0) || (97...102).contains($0) }
    }
}
