import Foundation

// Pin fixture filing independently of wall-clock dispatch and trace reads, and
// keep fixture captures newer than the 1970-era duty ticks, as wall-clock filing does.
package let pinnedCaptureInstant = Date(timeIntervalSince1970: 1_700_000_000)
