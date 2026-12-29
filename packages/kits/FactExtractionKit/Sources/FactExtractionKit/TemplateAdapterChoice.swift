public enum TemplateAdapterChoice: Sendable, Equatable {
    case serveBase
    case serve(adapterID: String)
    case unavailable(reason: String)
}
