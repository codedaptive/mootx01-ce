public func chooseTemplateAdapter(
    template: String,
    table: TemplateAdapterTable,
    loader: some TemplateAdapterLoader
) async -> TemplateAdapterChoice {
    guard let row = table.row(for: template) else {
        return .unavailable(reason: "no adapter for \(template)")
    }
    guard row.pick != .base, let adapterID = row.adapterID else { return .serveBase }
    switch await loader.load(adapterID: adapterID) {
    case .loaded:
        return .serve(adapterID: adapterID)
    case .notInstalled:
        return .unavailable(reason: "adapter \(adapterID) not installed")
    case .refused(let reason):
        return .unavailable(reason: reason)
    }
}
