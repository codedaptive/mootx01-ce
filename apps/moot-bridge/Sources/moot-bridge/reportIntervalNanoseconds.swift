/// The flush interval, in nanoseconds, for `--report-interval`. Absent means 30 seconds.
/// Otherwise the text must read as a finite Double above zero, its nanosecond value must fit
/// in a UInt64, and that value must truncate to at least one nanosecond. Anything else throws
/// an error that names the option.
func reportIntervalNanoseconds(_ raw: String?) throws -> UInt64 {
    guard let raw else { return 30_000_000_000 }
    let refusal = MCPError(description:
        "--report-interval must be a finite number of seconds above zero whose nanosecond value fits in a UInt64 and is at least 1 ns, got \"\(raw)\"")
    guard let seconds = Double(raw), seconds.isFinite, seconds > 0 else { throw refusal }
    let nanoseconds = seconds * 1_000_000_000
    // Compare as a Double first: converting an out-of-range Double to UInt64 traps.
    // Double(UInt64.max) is 2^64, so the comparison is exact for every value that fits.
    guard nanoseconds < Double(UInt64.max) else { throw refusal }
    let truncated = UInt64(nanoseconds)
    guard truncated >= 1 else { throw refusal }
    return truncated
}
