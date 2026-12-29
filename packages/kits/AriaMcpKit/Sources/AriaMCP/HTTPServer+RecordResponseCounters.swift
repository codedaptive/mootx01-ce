import Synchronization

extension HTTPServer {
    static func recordResponseCounters(status: Int) {
        switch status {
        case 400..<500: _ = global4xxCounter.add(1, ordering: .relaxed)
        case 500..<600: _ = global5xxCounter.add(1, ordering: .relaxed)
        default: break
        }
        if status != 202 { _ = globalRPCCounter.add(1, ordering: .relaxed) }
    }
}
