// ServeMounts+DatabaseFiles.swift
//
// The files an open of a mount can create, and the presence test on one of them.

#if os(macOS)
import Foundation
import ArgumentParser
import AriaMCP
import AriaResident
import GeniusLocusKit
import LocusKit
import MootEstateOpen
import MootInstallerCore
import MootProductIdentity
import PersistenceKit
import os

extension ServeMounts {
    /// The files an open of `record` can create: the database and its `-wal` and `-shm`
    /// sidecars, beside it.
    static func databaseFiles(of record: EstateRecord) -> [URL] {
        let database = record.databaseURL
        return [database,
                URL(fileURLWithPath: database.path + "-wal"),
                URL(fileURLWithPath: database.path + "-shm")]
    }

    /// Whether anything is at `url`, a dangling symbolic link included: the item's own
    /// attributes are read, and a link is not followed.
    static func fileIsPresent(_ url: URL) -> Bool {
        (try? FileManager.default.attributesOfItem(atPath: url.path)) != nil
    }
}

#endif
