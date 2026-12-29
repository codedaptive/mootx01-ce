// EstateCatalog+unlinkVerifiedManifest.swift
//
// Unlinking an estate's `estate.json` once its path is verified.
// Part of the estate catalog; the overview is in EstateCatalog.swift.

import Foundation

extension EstateCatalog {

    /// Unlink `record`'s manifest once its files are verified to stay inside the
    /// estate directory and the manifest path is a regular file.
    static func unlinkVerifiedManifest(of record: EstateRecord) throws {
        let url = record.manifestURL
        try verifyFilesStayInside(record)
        switch lstatState(of: url) {
        case .absent:
            return
        case .unknown(let reason):
            throw EstateCatalogError.unreadableEstateManifest(
                url: url, detail: "cannot tell whether \(url.path) exists: \(reason); nothing removed")
        case .present(let isRegularFile):
            guard isRegularFile else {
                throw EstateCatalogError.unreadableEstateManifest(url: url, detail: "not a regular file; left in place")
            }
        }
        // The file is removed without being read: its content is not consulted.
        do {
            try FileManager.default.removeItem(at: url)
        } catch {
            throw EstateCatalogError.unwritableCatalog(url: url, detail: error.localizedDescription)
        }
    }
}
