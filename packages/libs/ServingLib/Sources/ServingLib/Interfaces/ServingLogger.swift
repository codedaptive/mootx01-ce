public protocol ServingLogger: Sendable {
    func log(_ message: String)
}
