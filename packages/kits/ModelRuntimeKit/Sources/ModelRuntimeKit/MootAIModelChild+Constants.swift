#if os(macOS)
import Foundation

extension MootAIModelChild {
    static let attempts = 2
    static let slotsPerChip = 2
    static let crashSignals: Set<Int32> = [SIGABRT, SIGSEGV, SIGBUS, SIGILL, SIGTRAP]
}
#endif
