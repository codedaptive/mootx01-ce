// ServeCommand+ResolvedCurrentExecutableURL.swift
//
// ServeCommand.resolvedCurrentExecutableURL: this process's executable from kernel or bundle metadata.

#if os(macOS)
import Foundation
import Security
import ArgumentParser
import AriaMCP
import GeniusLocusKit
import GeniusLocusKitSchemaMigrations
import LocusKit
import PersistenceKit
import PersistenceKitInMemory
import PersistenceKitSQLite
import MootInstallerCore
import MootEstateOpen
import MootProductIdentity
import AriaResident
import FactExtractionKit
import FactExtractionKitProviders
import MootFactExtractorActivation
import Darwin

extension ServeCommand {
    /// Resolve this process's executable from kernel/bundle metadata instead of
    /// trusting `argv[0]`, which may be a relative command name from PATH and
    /// therefore attacker-controlled via the current working directory.
    static func resolvedCurrentExecutableURL() -> URL? {
        if let bundleURL = Bundle.main.executableURL,
           bundleURL.isFileURL,
           bundleURL.path.first == "/" {
            return bundleURL
        }

        var size: UInt32 = 0
        _ = _NSGetExecutablePath(nil, &size)
        guard size > 0 else { return nil }

        var buffer = [CChar](repeating: 0, count: Int(size))
        let result = buffer.withUnsafeMutableBufferPointer { pointer in
            _NSGetExecutablePath(pointer.baseAddress, &size)
        }
        guard result == 0 else { return nil }

        // Decode up to the NUL terminator; the buffer is sized by the first
        // _NSGetExecutablePath call and is always terminated.
        let bytes = buffer.prefix { $0 != 0 }.map { UInt8(bitPattern: $0) }
        let path = String(decoding: bytes, as: UTF8.self)
        guard path.first == "/" else { return nil }
        return URL(fileURLWithPath: path)
    }
}

#endif
