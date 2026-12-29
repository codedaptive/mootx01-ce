import Foundation

/// The provider's on-disk layout inside the App Group container. Every state
/// file the substrate owns lives beside the lock, under one directory the
/// hygiene rules validate.
public struct ProviderRootLayout: Sendable, Equatable {

    /// The provider directory: `<container>/Library/Application Support/MOOTx01/provider`
    /// (or a validated proof context beneath it).
    public let providerDirectory: URL

    /// Whether this layout is the production one or a proof context —
    /// stamped by `resolve` and consumed by `ProviderLock.acquire` so the
    /// lock proof carries its provenance.
    public let context: ProviderLayoutContext

    /// The exclusive provider lock file.
    public var lockFile: URL { providerDirectory.appendingPathComponent("provider.lock") }

    /// The durable generation record.
    public var generationsFile: URL { providerDirectory.appendingPathComponent("generations.v1") }

    /// The lease consumption journal (single-use enforcement, journal-first
    /// pattern).
    public var leaseJournal: URL { providerDirectory.appendingPathComponent("lease-consumption.journal") }

    /// The published descriptor. In the production layout it sits beside —
    /// not inside — the provider directory (readers are clients, and the
    /// provider directory itself never needs to be readable by them); in a
    /// proof context it nests INSIDE the context so a proof run can never
    /// write at the production descriptor location.
    public let descriptorFile: URL

    /// The durable migration-grant consumption journal (one-use
    /// enforcement for attended grants — same journal-first shape as leases).
    public var grantJournal: URL { providerDirectory.appendingPathComponent("grant-consumption.journal") }

    /// The durable migration receipt (staged→committed
    /// ordering). Lives beside the lock so receipt writes share the hygiene
    /// and serialization guarantees of every other provider state file.
    public var migrationReceiptFile: URL { providerDirectory.appendingPathComponent("migration-receipt.v1.json") }

    /// The migration CHALLENGE file: written by the provider when
    /// it enters awaiting-migration-grant, read by the attended app. Beside
    /// the descriptor — not inside the provider directory — because its
    /// reader is a CLIENT process, exactly like the descriptor's readers.
    public var migrationChallengeFile: URL {
        descriptorFile.deletingLastPathComponent()
            .appendingPathComponent("migration-challenge.v1.json")
    }

    /// The migration GRANT envelope file: the ONE place
    /// opaque bookmark bytes may exist. Written by the attended app, consumed
    /// once by the provider, removed after committed success or terminal
    /// abort. Beside the descriptor for the same cross-process reason.
    public var migrationGrantFile: URL {
        descriptorFile.deletingLastPathComponent()
            .appendingPathComponent("migration-grant.v1.json")
    }

    /// The durable provider preference file.
    ///
    /// Lives in `supportDirectory` BESIDE the descriptor — same custody
    /// namespace as `migrationGrantFile` and `migrationChallengeFile` — and
    /// NOT inside `providerDirectory` (mode 0700, daemon-written).  The app
    /// is a legitimate writer here; the daemon is a read-only consumer that
    /// validates MAC + monotonic generation without holding the provider lock
    /// (the preference sits below the lock in the authority hierarchy).
    public var preferenceFile: URL {
        descriptorFile.deletingLastPathComponent()
            .appendingPathComponent("provider-preference.v1.json")
    }

    /// Build a layout rooted at an already-resolved provider directory.
    /// Internal: callers go through `resolve`.
    internal init(providerDirectory: URL, descriptorFile: URL, context: ProviderLayoutContext) {
        self.providerDirectory = providerDirectory
        self.descriptorFile = descriptorFile
        self.context = context
    }

    /// Resolve the layout through the injected resolver.
    ///
    /// - Parameters:
    ///   - resolver: The injected App Group resolver.
    ///   - groupIdentifier: The App Group to resolve.
    ///   - proofContext: When non-nil, a UUID STRING naming a proof namespace
    ///     nested beneath the provider directory. The value must parse as a
    ///     UUID — it is a leaf name, never a path, so a proof driver can name
    ///     a scratch context without ever supplying a root (the resolver stays the only
    ///     source of the root; the
    ///     shell's argv carries a context NAME, not a location).
    /// - Throws: `DaemonProviderError.rootUnresolvable` when the resolver
    ///   returns nil or the proof context is not a UUID.
    public static func resolve(
        resolver: any ProviderRootResolving,
        groupIdentifier: String,
        proofContext: String? = nil
    ) throws -> ProviderRootLayout {
        guard let container = resolver.containerURL(
            forSecurityApplicationGroupIdentifier: groupIdentifier
        ) else {
            throw DaemonProviderError.rootUnresolvable
        }
        let supportDirectory = container
            .appendingPathComponent("Library", isDirectory: true)
            .appendingPathComponent("Application Support", isDirectory: true)
            .appendingPathComponent("MOOTx01", isDirectory: true)
        let productionProvider = supportDirectory.appendingPathComponent("provider", isDirectory: true)

        guard let context = proofContext else {
            return ProviderRootLayout(
                providerDirectory: productionProvider,
                descriptorFile: supportDirectory.appendingPathComponent("daemon-descriptor.v2.json"),
                context: .production
            )
        }
        // The context is a NAME: it must round-trip through UUID parsing, so
        // no separator, dot-dot, or path fragment can survive into the tree.
        guard let contextUUID = UUID(uuidString: context) else {
            throw DaemonProviderError.rootUnresolvable
        }
        let proofDirectory = productionProvider
            .appendingPathComponent("proof", isDirectory: true)
            .appendingPathComponent(contextUUID.uuidString, isDirectory: true)
        return ProviderRootLayout(
            providerDirectory: proofDirectory,
            descriptorFile: proofDirectory.appendingPathComponent("daemon-descriptor.v2.json"),
            context: .proof
        )
    }
}
