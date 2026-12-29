// EstateCatalog+verifyFilesStayInside.swift
//
// The check that an estate's files are regular files inside its directory.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation
import MootProductIdentity
import OSLog
import Synchronization

extension EstateCatalog {

    public static func verifyFilesStayInside(_ record: EstateRecord) throws {
        if let attributes = try? FileManager.default.attributesOfItem(atPath: record.directory.path),
           attributes[.type] as? FileAttributeType == .typeSymbolicLink {
            throw EstateCatalogError.unreadableEstateManifest(
                url: record.manifestURL,
                detail: "'\(record.directory.path)' is a symbolic link, not an estate directory")
        }
        let directory = record.directory.resolvingSymlinksInPath().standardizedFileURL.path
        for url in record.ownedFileURLs {
            guard let attributes = try? FileManager.default.attributesOfItem(atPath: url.path) else { continue }
            if attributes[.type] as? FileAttributeType == .typeSymbolicLink {
                throw EstateCatalogError.unreadableEstateManifest(
                    url: record.manifestURL,
                    detail: "\(url.lastPathComponent) is a symbolic link; estate files must be regular files in \(record.directory.path)")
            }
            let resolved = url.resolvingSymlinksInPath().standardizedFileURL.path
            guard MootProductIdentity.hasUnicodeScalarPrefix(resolved, directory + "/") else {
                throw EstateCatalogError.unreadableEstateManifest(
                    url: record.manifestURL,
                    detail: "\(url.lastPathComponent) resolves outside the estate directory")
            }
        }
    }
}
