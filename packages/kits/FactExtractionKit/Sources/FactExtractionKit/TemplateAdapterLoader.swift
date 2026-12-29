public protocol TemplateAdapterLoader: Sendable {
    func load(adapterID: String) async -> TemplateAdapterLoad
}
