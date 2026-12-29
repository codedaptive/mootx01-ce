//! `read_bodies`: Read at `Full` the bodies of `ids` that `bodies` does not hold yet, in one
//! batched by-id read (`Estate::get_drawers_at`), and keep them in `bodies`.

use super::*;

// MARK: - Late body reads

/// Read at `Full` the bodies of `ids` that `bodies` does not hold yet, in one
/// batched by-id read (`Estate::get_drawers_at`), and keep them in `bodies`.
/// `reads` counts the reads made.
pub(super) fn read_bodies(
    estate: &locus_kit::estate::Estate,
    ids: &[String],
    bodies: &mut HashMap<String, String>,
    reads: &mut usize,
) -> Result<(), locus_kit::error::LocusKitError> {
    let missing: Vec<String> = ids.iter().filter(|id| !bodies.contains_key(*id)).cloned().collect();
    if missing.is_empty() { return Ok(()); }
    let rows = estate.get_drawers_at(&missing, HydrationLevel::Full)?;
    *reads += 1;
    for d in rows { bodies.insert(d.id, d.content); }
    Ok(())
}
