// SeamEstate.swift
//
// Shared by SwapSeamTests.swift and SwapSeamTests+CanonicalWatch.swift (unit).

import Foundation

/// The files a swap starts from, written into `dir`: the original with its `-wal` and
/// `-shm` siblings, and the encrypted copy beside it.
public struct SeamEstate {
    public let dir: URL
    public let original: URL
    public let wal: URL
    public let shm: URL
    public let copy: URL
    /// Where the swap sets the original aside: the estate's name with `.pre-encryption` appended.
    public let aside: URL

    /// Writes the original, its two siblings and the encrypted copy into `dir`.
    public init(in dir: URL) throws {
        self.dir = dir
        original = dir.appendingPathComponent("estate.sqlite")
        wal = dir.appendingPathComponent("estate.sqlite-wal")
        shm = dir.appendingPathComponent("estate.sqlite-shm")
        copy = dir.appendingPathComponent("estate.sqlite.encrypting")
        aside = dir.appendingPathComponent("estate.sqlite.pre-encryption")
        try seamOriginalBytes.write(to: original)
        try seamWalBytes.write(to: wal)
        try seamShmBytes.write(to: shm)
        try seamCopyBytes.write(to: copy)
    }

    /// Where the swap sidelines the sibling with `suffix`: the aside path with the suffix appended.
    public func sidelined(_ suffix: String) -> URL {
        dir.appendingPathComponent("estate.sqlite.pre-encryption" + suffix)
    }
}
