// RequiredModels+payloadModelsDirectories.swift
//
// Where the required-model step looks for a release payload's model
// packages: the models directories beside a binary, and those of an
// extracted release archive.

import Foundation
import MootProductIdentity

extension RequiredModels {
    /// The models directories a release payload beside `binaryURL` may hold:
    /// the extracted archive's layout (`<dir>/share/mootx01/models`) and the
    /// installed layout (`MootProductIdentity.InstalledShare.modelsDirectory`).
    /// Symlinks in `binaryURL` are resolved first, so a binary launched through
    /// a PATH link finds the payload beside the real binary.
    static func payloadModelsDirectories(besideBinary binaryURL: URL) -> [URL] {
        let binary = resolvingSymlinks(binaryURL)
        let directory = binary.deletingLastPathComponent()
        return [directory.appendingPathComponent("share/mootx01/models", isDirectory: true).standardizedFileURL,
                MootProductIdentity.InstalledShare.modelsDirectory(executableURL: binary)]
    }

    /// The models directories of a release payload directory (an extracted
    /// archive): `<dir>/share/mootx01/models`.
    static func payloadModelsDirectories(payloadDirectory: URL) -> [URL] {
        [payloadDirectory.appendingPathComponent("share/mootx01/models", isDirectory: true).standardizedFileURL]
    }

    /// `url` with its symlinks resolved by realpath(3), or `url` as given when
    /// realpath fails (a path that does not exist). realpath, not Foundation's
    /// resolvingSymlinksInPath, which can strip /private on macOS: realpath
    /// keeps the spelling Rust's canonicalize gives.
    private static func resolvingSymlinks(_ url: URL) -> URL {
        url.path(percentEncoded: false).withCString { path in
            guard let canonical = realpath(path, nil) else { return url }
            defer { free(canonical) }
            return URL(fileURLWithPath: String(cString: canonical))
        }
    }
}
