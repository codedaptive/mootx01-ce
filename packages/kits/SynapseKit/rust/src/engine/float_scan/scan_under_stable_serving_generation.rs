//! `scan_under_stable_serving_generation`: the retry that keeps a paged scan
//! inside one serving generation.

/// Run a paged scan so that its result belongs to one serving generation.
///
/// A paged scan reads several pages, so a publish flip (the serving
/// generation moving from `g` to `g+1`, then the superseded rows being
/// reclaimed) can land between two of them. `scan` is called with the
/// generation read before the scan; afterwards the generation is read again,
/// and when it moved the scan is repeated under the new one, up to
/// `max_attempts` times. Returns `None` when the generation kept moving for
/// every attempt, which the caller reports as an error rather than ranking a
/// mix of generations.
pub fn scan_under_stable_serving_generation<T, E>(
    max_attempts: usize,
    mut current_generation: impl FnMut() -> Result<i64, E>,
    mut scan: impl FnMut(i64) -> Result<T, E>,
) -> Result<Option<(i64, T)>, E> {
    for _ in 0..max_attempts {
        let generation = current_generation()?;
        let result = scan(generation)?;
        if current_generation()? == generation {
            return Ok(Some((generation, result)));
        }
    }
    Ok(None)
}
