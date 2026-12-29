extension ResidentAdapterChoice {
    public func adapter(for request: LoRAAdapterBoundRequest, base: LoRABaseManifest,
                        cache: LoRAAdapterCache) async throws(LoRARefusal) -> LoRAAdapter {
        if let adapter = selection(base: base) { return adapter }
        return try await cache.adapter(for: request)
    }

    private func selection(base: LoRABaseManifest) -> LoRAAdapter? {
        switch self {
        case .zero: LoRAAdapter.zero(base: base)
        case .named: nil
        }
    }
}
