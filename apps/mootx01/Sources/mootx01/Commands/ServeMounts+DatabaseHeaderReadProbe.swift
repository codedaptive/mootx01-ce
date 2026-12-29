// ServeMounts+DatabaseHeaderReadProbe.swift
//
// The test seam that sees a mount's open read its database header, so tests can show that a
// mount `openAll` skips as a repeat (`HeldEstates`) is not read at its open, and can mark
// when each mount's open starts to order it against other output.

#if os(macOS)
import Foundation

extension ServeMounts {

    /// Called with a mount's database URL right before its open's own header read (the
    /// new-estate test in `openStorageAndWire`). The posture pass (`preparePostures`) reads
    /// each mount's header earlier, before the served estate or any mount is open, so before
    /// anything is held; this seam does not see that read. Exists for tests, which record the
    /// URLs to show that a skipped mount's database is not read at its open, or to mark when
    /// a mount's open starts. Production leaves it nil.
    @TaskLocal static var databaseHeaderReadProbe: (@Sendable (URL) -> Void)?
}

#endif
