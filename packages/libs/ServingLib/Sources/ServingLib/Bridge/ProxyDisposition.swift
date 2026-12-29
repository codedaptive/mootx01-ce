public enum ProxyDisposition: Sendable, Equatable {
    case silent
    case relay
    case error(String)
}
