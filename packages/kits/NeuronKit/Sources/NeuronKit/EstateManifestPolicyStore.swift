// EstateManifestPolicyStore.swift
// Over 150 lines: both stores hold the file-private `EstateManifestCodec`, so they share its file (S-551 item 4).
//
// Manifest-backed implementations of the dreaming and maintenance policy
// stores. These satisfy the daemon persistence seams by
// reading and writing the estate manifest THROUGH the public substrate
// interface (`GeniusLocusKit.meta(in:key:)` / `setMeta(in:key:value:)`),
// so policy, bandit, and daemon cycle state survive a process restart.
//
// Why this lives in NeuronKit, not GeniusLocusKit: the policy-store protocols
// and the daemon-state types are declared in NeuronKit; a conformer must import
// NeuronKit. GeniusLocusKit sits BELOW NeuronKit (NK → GLK → LocusKit), so GLK
// cannot import NK without a circular dependency. NeuronKit is the only package
// that sees both the protocols and the GLK estate surface — the same rationale
// as EstateDreamingReader. The substrate OWNS the durable key-value storage;
// NeuronKit owns the typed serialization of what goes in it (Interface Rules:
// features owned at the lowest level; data flows through public interfaces).

import Foundation
import GeniusLocusKit

/// Deterministic JSON encoder (sorted keys) so the persisted manifest value is
/// byte-stable across writes — matches the substrate's `.sortedKeys` convention.
private let neuronKitManifestEncoder: JSONEncoder = {
    let e = JSONEncoder()
    e.outputFormatting = [.sortedKeys]
    return e
}()

/// Shared estate-manifest JSON load/save over one estate's manifest get and set.
/// A present-but-undecodable value returns nil (fail-soft: the daemon falls back
/// to its defaults rather than crashing on a manifest written by a newer schema).
private struct EstateManifestCodec: Sendable {
    /// The manifest value stored under a key, nil when absent.
    let meta: @Sendable (String) async throws -> String?
    /// Stores a manifest value under a key: `(key, value)`.
    let setMeta: @Sendable (String, String) async throws -> Void

    /// Binds the manifest get and set to GeniusLocusKit's handle-scoped
    /// `meta(in:key:)` and `setMeta(in:key:value:)` verbs.
    static func estate(handle: EstateHandle, kit: GeniusLocusKit) -> EstateManifestCodec {
        EstateManifestCodec(
            meta: { key in try await kit.meta(in: handle, key: key) },
            setMeta: { key, value in try await kit.setMeta(in: handle, key: key, value: value) })
    }

    func load<T: Decodable>(_ type: T.Type, key: String) async throws -> T? {
        guard let json = try await meta(key),
              let data = json.data(using: .utf8)
        else { return nil }
        return try? JSONDecoder().decode(T.self, from: data)
    }

    func save<T: Encodable>(_ value: T, key: String) async throws {
        let data = try neuronKitManifestEncoder.encode(value)
        guard let json = String(data: data, encoding: .utf8) else { return }
        try await setMeta(key, json)
    }
}

/// Manifest-backed `DreamingPolicyStore`: persists the dreaming policy, the
/// Thompson-Sampling bandit, and the daemon's cycle state to the estate manifest.
public struct EstateManifestDreamingPolicyStore: DreamingPolicyStore {

    private let manifest: EstateManifestCodec

    /// Construct a store bound to the addressed estate.
    public init(handle: EstateHandle, kit: GeniusLocusKit) {
        manifest = .estate(handle: handle, kit: kit)
    }

    /// Construct a store over the given manifest get and set. The public
    /// `init(handle:kit:)` binds them to `GeniusLocusKit.meta(in:key:)` and
    /// `setMeta(in:key:value:)`; tests pass an in-memory manifest so the
    /// store's encoding round-trips with no estate.
    ///
    /// - Parameters:
    ///   - meta: the manifest value stored under a key, nil when absent.
    ///   - setMeta: stores a manifest value under a key, as `(key, value)`.
    init(
        meta: @escaping @Sendable (String) async throws -> String?,
        setMeta: @escaping @Sendable (String, String) async throws -> Void
    ) {
        manifest = EstateManifestCodec(meta: meta, setMeta: setMeta)
    }

    public func loadPolicy() async throws -> DreamingPolicy? {
        try await manifest.load(
            DreamingPolicy.self, key: NeuronKitManifestKey.dreamingPolicy)
    }

    public func savePolicy(_ policy: DreamingPolicy) async throws {
        try await manifest.save(
            policy, key: NeuronKitManifestKey.dreamingPolicy)
    }

    public func loadBandit() async throws -> SolverBandit? {
        try await manifest.load(
            SolverBandit.self, key: NeuronKitManifestKey.dreamingBandit)
    }

    public func saveBandit(_ bandit: SolverBandit) async throws {
        try await manifest.save(
            bandit, key: NeuronKitManifestKey.dreamingBandit)
    }

    public func loadDaemonState() async throws -> DreamingDaemonState? {
        try await manifest.load(
            DreamingDaemonState.self, key: NeuronKitManifestKey.dreamingState)
    }

    public func saveDaemonState(_ state: DreamingDaemonState) async throws {
        try await manifest.save(
            state, key: NeuronKitManifestKey.dreamingState)
    }
}

/// Manifest-backed `MaintenancePolicyStore`: persists the maintenance policy and
/// the daemon's cycle state to the estate manifest.
public struct EstateManifestMaintenancePolicyStore: MaintenancePolicyStore {

    private let manifest: EstateManifestCodec

    /// Construct a store bound to the addressed estate.
    public init(handle: EstateHandle, kit: GeniusLocusKit) {
        manifest = .estate(handle: handle, kit: kit)
    }

    /// Construct a store over the given manifest get and set. The public
    /// `init(handle:kit:)` binds them to `GeniusLocusKit.meta(in:key:)` and
    /// `setMeta(in:key:value:)`; tests pass an in-memory manifest so the
    /// store's encoding round-trips with no estate.
    ///
    /// - Parameters:
    ///   - meta: the manifest value stored under a key, nil when absent.
    ///   - setMeta: stores a manifest value under a key, as `(key, value)`.
    init(
        meta: @escaping @Sendable (String) async throws -> String?,
        setMeta: @escaping @Sendable (String, String) async throws -> Void
    ) {
        manifest = EstateManifestCodec(meta: meta, setMeta: setMeta)
    }

    public func loadPolicy() async throws -> MaintenancePolicy? {
        try await manifest.load(
            MaintenancePolicy.self, key: NeuronKitManifestKey.maintenancePolicy)
    }

    public func savePolicy(_ policy: MaintenancePolicy) async throws {
        try await manifest.save(
            policy, key: NeuronKitManifestKey.maintenancePolicy)
    }

    public func loadDaemonState() async throws -> MaintenanceDaemonState? {
        try await manifest.load(
            MaintenanceDaemonState.self, key: NeuronKitManifestKey.maintenanceState)
    }

    public func saveDaemonState(_ state: MaintenanceDaemonState) async throws {
        try await manifest.save(
            state, key: NeuronKitManifestKey.maintenanceState)
    }
}
