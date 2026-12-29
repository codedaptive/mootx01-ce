// sha256/secure_zero.rs: volatile wipe of secret buffers. The one `unsafe` block is a
// `write_volatile` through an exclusive element reference, so the optimiser cannot drop the wipe.

/// Overwrites every element of `buf` with `T::default()`, in place, keeping its length.
///
/// Used to wipe secret material (SHA-256 message and schedule buffers, HKDF PRK,
/// T(n) and HMAC key blocks, PBKDF2 U, T, block input and output tail) once no longer needed.
///
/// Each element is written with `write_volatile`, which the optimiser may not
/// elide as a dead store. The `compiler_fence` after the loop stops later
/// accesses from being moved above the wipe. A `Vec` is wiped only up to its
/// length; any spare capacity past `len` is not covered, so callers size their
/// buffers exactly to avoid reallocation.
pub(crate) fn secure_zero<T: Copy + Default>(buf: &mut [T]) {
    for slot in buf.iter_mut() {
        // SAFETY: `slot` is a valid, aligned, exclusive reference to one element
        // of `buf`, so writing a `T` through it is sound.
        unsafe { core::ptr::write_volatile(slot, T::default()) };
    }
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
}
