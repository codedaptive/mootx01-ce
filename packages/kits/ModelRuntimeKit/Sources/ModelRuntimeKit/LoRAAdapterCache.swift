import Foundation

public actor LoRAAdapterCache {
    private let base: LoRABaseManifest
    private let manager: ModelRuntimeManager
    private let locate: @Sendable (String) -> URL?
    private let load: @Sendable (URL, LoRABaseManifest) throws(LoRARefusal) -> LoRAAdapter
    private var held: [String: LoRAAdapter] = [:]
    private var loading: [String: Task<Result<LoRAAdapter, LoRARefusal>, Never>] = [:]
    private var releasing: [String: Task<Void, Never>] = [:]

    public init(base: LoRABaseManifest, manager: ModelRuntimeManager, locate: @escaping @Sendable (String) -> URL?) {
        self.init(base: base, manager: manager, locate: locate, load: LoRAAdapter.load(directory:base:))
    }

    init(base: LoRABaseManifest, manager: ModelRuntimeManager, locate: @escaping @Sendable (String) -> URL?,
         load: @escaping @Sendable (URL, LoRABaseManifest) throws(LoRARefusal) -> LoRAAdapter) {
        self.base = base; self.manager = manager; self.locate = locate; self.load = load
    }

    public func adapter(for request: LoRAAdapterBoundRequest) async throws(LoRARefusal) -> LoRAAdapter {
        let id = request.adapterID
        guard !id.isEmpty else { throw .noAdapter(requestID: request.requestID) }
        return try await adapter(id: id)
    }

    public func adapter(id: String) async throws(LoRARefusal) -> LoRAAdapter {
        guard !id.isEmpty else { throw .adapterNotInstalled(adapter: id) }
        while let release = releasing[id] { await release.value }
        if let adapter = held[id] { return adapter }
        if let current = loading[id] { return try await current.value.get() }
        guard let directory = locate(id) else { throw .adapterNotInstalled(adapter: id) }
        let task = Task { await loadAndHold(id, from: directory) }
        loading[id] = task
        return try await task.value.get()
    }

    public func release(adapterID: String) async {
        _ = await loading[adapterID]?.value
        guard held.removeValue(forKey: adapterID) != nil else { return }
        let task = Task {
            await manager.releaseAdapterCharge(id: adapterID)
            releasing[adapterID] = nil
        }
        releasing[adapterID] = task
        await task.value
    }

    private func loadAndHold(_ id: String, from directory: URL) async -> Result<LoRAAdapter, LoRARefusal> {
        defer { loading[id] = nil }
        let loaded = await Task.detached { [base, load] in
            Result { () throws(LoRARefusal) -> LoRAAdapter in try load(directory, base) }
        }.value
        guard case .success(let adapter) = loaded else { return loaded }
        guard adapter.adapterID == id else { return .failure(.adapterNotInstalled(adapter: id)) }
        do { try await manager.chargeAdapter(id: id, bytes: adapter.installedBytes) }
        catch { return .failure(.resourceDenied(adapter: id)) }
        held[id] = adapter
        return loaded
    }
}
