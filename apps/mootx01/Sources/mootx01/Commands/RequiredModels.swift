import CryptoKit
import Foundation
import MootInstallerCore
import MootProductIdentity

struct RequiredModels: Sendable {
    /// The list row's platform this port installs. The Swift port ships on
    /// macOS (Core AI assets); a Linux build reads the candle assets.
    static var thisPlatform: String {
        #if os(macOS)
        "apple"
        #else
        "linux"
        #endif
    }

    /// The fetch's byte cap for one release asset. The list pins no asset
    /// size (the sha256 is the authority for the bytes); the cap only bounds
    /// a runaway transfer, so it sits well above any listed package.
    static let maximumArchiveBytes: Int64 = 2 << 30

    /// The framing tag of the directory digest, as in manifest_tools.py
    /// `DIRECTORY_HASH_DOMAIN`.
    static let directoryDigestDomain = Data("mootx01-directory-sha256-v1\0".utf8)

    /// The env var through which `mootx01 upgrade` hands the re-executed
    /// binary the directory it extracted the release archive into, so the
    /// required-model step copies the archive's packages instead of fetching
    /// them again. An unknown variable to an older binary, so a downgrade's
    /// re-exec is unaffected.
    static let payloadDirectoryEnvironmentKey = "MOOTX01_UPGRADE_PAYLOAD_DIR"

    /// The installed share slot this step fills.
    let modelsDirectory: URL
    /// Release payload models directories tried before a fetch, in order; one
    /// equal to `modelsDirectory` is skipped.
    let payloadDirectories: [URL]
    /// The GitHub repository slug the release assets come from.
    let repo: String
    let github: any GitHubAccess
    let fetch: ModelPackageInstaller.Fetch
}
