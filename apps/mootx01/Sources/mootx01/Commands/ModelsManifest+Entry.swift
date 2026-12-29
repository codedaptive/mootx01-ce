// ModelsManifest+Entry.swift
//
// One models-manifest package entry and its archive byte bound.

import Foundation
#if canImport(FoundationNetworking)
import FoundationNetworking
#endif
import ModelRuntimeKit
import MootInstallerCore
import MootProductIdentity

extension ModelsManifest {
    struct Entry: Equatable {
        let id: String
        let kind: Kind
        let shape: String?
        let runtime: String
        let url: URL
        let sha256: String
        let weightsID: String
        let files: [InstalledModelPackage.File]
        let isDefault: Bool

        /// The most bytes the release tarball may hold: its pinned files, a
        /// 1 KiB tar header and padding allowance per file, a thirty-second
        /// for gzip on incompressible data, and 1 MiB for directories and the
        /// archive's end. A fetch past it stops during the transfer, so a
        /// hostile host cannot fill the disk before the sha256 check refuses
        /// the bytes. The arithmetic saturates at `Int64.max`, so a manifest's
        /// pins can never overflow it.
        var maximumArchiveBytes: Int64 {
            func add(_ a: Int64, _ b: Int64) -> Int64 {
                let (sum, overflow) = a.addingReportingOverflow(b)
                return overflow ? .max : sum
            }
            let total = files.reduce(Int64(0)) { add($0, max(0, $1.bytes)) }
            let (perFile, overflow) = Int64(1024).multipliedReportingOverflow(by: Int64(files.count) + 1)
            return add(add(add(total, total / 32), overflow ? .max : perFile), 1 << 20)
        }
    }
}
