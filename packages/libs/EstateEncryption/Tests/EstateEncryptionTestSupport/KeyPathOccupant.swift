// KeyPathOccupant.swift
//
// Shared by the key-custody tests of load, repair, create, remove, read and the
// harness pair.
// Fenced behind MOOTX01_HARNESS_KEYFILE, as CustodyScratch is: it takes one, and a
// build without the trait never compiles either.

#if MOOTX01_HARNESS_KEYFILE

import Foundation
import Testing

/// The kinds of non-regular entry the K-3 gates plant at the key path.
public enum KeyPathOccupant: String, CaseIterable, Sendable, CustomTestStringConvertible {
    case danglingLink, linkToFile, directory
    public var testDescription: String { rawValue }
    public var expectedKind: String { self == .directory ? "directory" : "symbolic link" }

    /// Plant the occupant at `scratch.keyURL`. Returns the link target, if any.
    @discardableResult
    public func plant(in scratch: CustodyScratch) throws -> URL? {
        switch self {
        case .danglingLink:
            let target = scratch.root.appendingPathComponent("nowhere")
            try FileManager.default.createSymbolicLink(at: scratch.keyURL, withDestinationURL: target)
            return target
        case .linkToFile:
            let target = scratch.root.appendingPathComponent("target-file")
            try Data("target bytes".utf8).write(to: target)
            try FileManager.default.createSymbolicLink(at: scratch.keyURL, withDestinationURL: target)
            return target
        case .directory:
            try FileManager.default.createDirectory(at: scratch.keyURL, withIntermediateDirectories: false)
            try Data("inside".utf8).write(to: scratch.keyURL.appendingPathComponent("inner"))
            return nil
        }
    }

    /// Assert the occupant and any target are exactly as planted.
    public func assertIntact(in scratch: CustodyScratch, target: URL?) throws {
        var info = stat()
        #expect(lstat(scratch.keyURL.path, &info) == 0)
        switch self {
        case .danglingLink:
            #expect(info.st_mode & S_IFMT == S_IFLNK)
            #expect(!FileManager.default.fileExists(atPath: target!.path))
        case .linkToFile:
            #expect(info.st_mode & S_IFMT == S_IFLNK)
            #expect(try Data(contentsOf: target!) == Data("target bytes".utf8))
        case .directory:
            #expect(info.st_mode & S_IFMT == S_IFDIR)
            #expect(try Data(contentsOf: scratch.keyURL.appendingPathComponent("inner"))
                == Data("inside".utf8))
        }
    }
}

#endif
