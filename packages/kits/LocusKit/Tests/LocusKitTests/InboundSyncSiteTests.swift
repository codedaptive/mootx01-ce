import Foundation
import Testing

/// A source tracer for sync-engine compositions, exercised on examples rather
/// than a repository scan. Given source text, `sites(in:)` finds each `.enable(manifest:storage:)` call, and
/// `failure` / `failures` decide whether its storage argument applies
/// LocusKit's inbound rules (LOCUSKIT_SPEC § INBOUND_DEVICE_LOCAL_BITS): it
/// must trace back to a `SensitivityFilteredStorage(` (which is built over an
/// `InboundSyncStorage`), possibly under a wrapper known to pass sync writes
/// through to its base. The ceiling wrapper is required, not only the inbound
/// one, because security amendment 1 makes it the exact handle every engine
/// holds (`SensitivityFilteredStorage.swift` header): a bare
/// `InboundSyncStorage(` passes only at a file named in
/// `bareInboundAllowedFiles`, which is empty. An engine forwarding its own
/// parameter to its state actor (`stateActor.enable`) is the engine itself,
/// not a composition, and is skipped.
///
/// A storage argument is traced by reading source text: a bare identifier is
/// followed to its `let` / `var` in the same function; a composition closure
/// called through a property (`syncStorageComposition?(filtered, manifest)`)
/// is followed into its argument and, through `closureFailures`, into every
/// closure literal passed for that property in the given sources. Anything
/// the tracer cannot follow fails, so an unreadable site is reported rather
/// than assumed safe.
@Suite("The engine.enable source tracer accepts only storage that applies the inbound sync rules")
struct InboundSyncSiteTests {

    /// The constructor every composition must reach: the sensitivity ceiling,
    /// built over the inbound rules.
    static let ceilingWrapper = "SensitivityFilteredStorage"

    /// Files (path suffixes) where an engine may be handed a bare
    /// `InboundSyncStorage(`: a composition with no sensitivity ceiling,
    /// admitted by name after review under security amendment 1. The set is empty.
    static let bareInboundAllowedFiles: Set<String> = []

    /// Wrappers known to forward `insertSync` / `upsertSync` to the storage
    /// they wrap (their `wrapping:` argument), so the rules below them still
    /// apply. GeniusLocusKit's `DerivationSyncStorage` passes inbound rows
    /// through (its `DerivedRowStore`). A new wrapper is added here only after
    /// its sync writes are checked to reach its base.
    static let passThroughWrappers: Set<String> = ["DerivationSyncStorage"]

    // MARK: Tests

    @Test("the tracer refuses raw, untraceable and unknown-wrapper storage, and follows a composition closure")
    func tracerDiscriminates() {
        func check(_ code: String, _ extra: [Source] = []) -> [String] {
            let sources = [Source(file: "Synthetic.swift", raw: code)] + extra
            return Self.failures(sources.flatMap { Self.sites(in: $0) }, sources: sources)
        }
        // Passing: direct, via a let, under a pass-through wrapper, multi-line.
        #expect(check("""
        func a(raw: any Storage) async throws {
            let filtered = SensitivityFilteredStorage(
                wrapping: raw, ceiling: .elevated)
            let derived = DerivationSyncStorage(wrapping: filtered)
            try await engine.enable(manifest: m, storage: derived)
            try await stateActor.enable(manifest: m, storage: storage)  // an engine forwarding its parameter
        }
        """).isEmpty)
        // Failing: a parameter, a let of raw storage, an unknown wrapper.
        let raw = check("""
        func b(storage: any Storage) async throws {
            try await engine.enable(manifest: m, storage: storage)
            let s = storage
            try await engine.enable(manifest: m, storage: s)
            try await engine.enable(manifest: m, storage: Stripper(wrapping: SensitivityFilteredStorage(wrapping: storage)))
            try await engine.enable(manifest: m, storage: InboundSyncStorage(wrapping: storage))
        }
        """)
        #expect(raw.count == 4, "\(raw)")
        #expect(raw.last?.contains("no sensitivity ceiling") == true, "a bare inbound wrapper fails on the ceiling: \(raw)")
        // A composition closure: followed into its argument and its literal.
        let service = """
        func enable() async throws {
            let filtered = SensitivityFilteredStorage(wrapping: rawStorage)
            let (admitted, m2) = comp?(filtered, manifest) ?? (filtered, manifest)
            try await engine.enable(manifest: m2, storage: admitted)
        }
        """
        let good = Source(file: "Good.swift", raw: ("let s = Service(comp: { filtered, manifest in\n let d = DerivationSyncStorage(wrapping: filtered)\n return (d, manifest)\n })"))
        let bad = Source(file: "Bad.swift", raw: ("let s = Service(comp: { filtered, manifest in\n return (rawStorage, manifest)\n })"))
        #expect(check(service, [good]).isEmpty)
        #expect(check(service, [good, bad]).count == 1)
        #expect(!check(service).isEmpty, "a composition with no closure literal cannot be shown safe")
    }
}
