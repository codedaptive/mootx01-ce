// SecureZero.swift: the in-place wipe of internal secret buffers.

import Foundation

/// Overwrites every element of `buffer` with zero, in place, and keeps its count.
///
/// Used to wipe internal secret material (SHA-256 padded tail, schedule and state buffers,
/// HKDF PRK, T(n) and HMAC key blocks, PBKDF2 U, T, block input and accumulator) once no
/// longer needed.
///
/// Wipes only storage that `buffer` uniquely owns after the call. Writing through
/// `withUnsafeMutableBytes` makes the array unique first, so if the array shares
/// storage with another value, the copy is what gets wiped and the other value
/// is untouched. Callers must therefore pass the array they own, after its last use.
///
/// `memset_s` is used instead of a plain assignment loop because the optimiser may
/// remove a store to memory that is never read again (a dead store). `memset_s` is
/// specified not to be removed. It is called with `smax == n`, so the only failure
/// it reports (`smax < n`) cannot occur, and its return value is discarded.
func secureZero<T: FixedWidthInteger>(_ buffer: inout [T]) {
    buffer.withUnsafeMutableBytes { raw in
        // An empty array may have no base address, and there is nothing to wipe.
        guard let base = raw.baseAddress, raw.count > 0 else { return }
        _ = memset_s(base, raw.count, 0, raw.count)
    }
}
