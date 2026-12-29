public enum PeakMemoryMethod: String, Sendable {
    case ruMaxrss = "ru_maxrss"
    case physFootprint = "phys_footprint"
    case vmHWM = "vm_hwm"
    case peakWorkingSet = "peak_working_set"

    public static var platformDefault: PeakMemoryMethod {
        #if os(macOS)
        .physFootprint
        #elseif os(Linux)
        .vmHWM
        #elseif os(Windows)
        .peakWorkingSet
        #else
        .ruMaxrss
        #endif
    }
}
