public protocol StderrLineSink: Sendable {
    func writeLine(_ line: String)
}
