import FactExtractionKit
import ModelRuntimeKit

struct LoRATemplateAdapterLoader: TemplateAdapterLoader {
    private let cache: LoRAAdapterCache

    init(cache: LoRAAdapterCache) {
        self.cache = cache
    }

    func load(adapterID: String) async -> TemplateAdapterLoad {
        do {
            _ = try await cache.adapter(id: adapterID)
            return templateAdapterLoad(nil)
        } catch {
            return templateAdapterLoad(error)
        }
    }
}
