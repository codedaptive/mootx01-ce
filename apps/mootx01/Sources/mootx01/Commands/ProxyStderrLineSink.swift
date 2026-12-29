#if os(macOS)
import ServingLib

struct ProxyStderrLineSink: StderrLineSink {
    func writeLine(_ line: String) {
        proxyStderrLog(line)
    }
}

#endif
