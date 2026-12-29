use lattice_lib::Fdc;

/// Loads lattice_lib's FDC artifacts and word-class table now, so the first
/// `lookup` does not pay for them.
///
/// The first `Fdc::is_available` call in a process builds the FDC bundle:
/// it parses the pinned lexicon, frame and signatures, seeds the word-class
/// table and initialises the novel-token cache. That costs seconds when
/// idle and tens of seconds under load. `warm` pays it on the calling
/// thread and returns. It reads no term, so it records no novel tokens and
/// has no effect on estate data.
///
/// Idempotent: the bundle is built once per process; later calls return
/// immediately. The call blocks, so run it on a blocking-capable thread
/// (for example `tokio::task::spawn_blocking`), not on an async executor.
///
/// Panics if the bundled artifacts fail to load, exactly as `lookup` does
/// (crash loud on missing artifacts).
pub fn warm() {
    if !Fdc::is_available() {
        panic!(
            "eidetic_lib: FDC artifacts failed to load — \
             build/configuration error. The bundled canon is missing \
             from this binary. No anchor can be produced. Fix the build."
        );
    }
}
