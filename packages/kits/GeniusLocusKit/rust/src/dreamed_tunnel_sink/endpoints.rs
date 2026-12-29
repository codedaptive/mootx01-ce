//! Where a dreamed tunnel's two endpoint drawers sit, for the dream sink's
//! `write_dreamed_tunnels`.

use locus_kit::error::LocusKitError;

/// A (wing, room) placement.
type Placement = (String, String);

/// The placement of each endpoint drawer, or the id of the first endpoint
/// that is absent, tombstoned, or has no resolvable wing and room.
pub(super) fn endpoints(
    estate: &locus_kit::estate::Estate,
    a: &str,
    b: &str,
) -> Result<Result<(Placement, Placement), String>, LocusKitError> {
    let mut placed: Vec<Placement> = Vec::with_capacity(2);
    for id in [a, b] {
        let drawer = match estate.get_drawer(id)? {
            Some(d) if d.tombstoned_at.is_none() => d,
            _ => return Ok(Err(id.to_string())),
        };
        let names = estate.resolve_drawer_node_names(std::slice::from_ref(&drawer.parent_node_id))?;
        match names.get(&drawer.parent_node_id) {
            Some((wing, room)) if !wing.is_empty() && !room.is_empty() => {
                placed.push((wing.clone(), room.clone()))
            }
            _ => return Ok(Err(id.to_string())),
        }
    }
    let mut placed = placed.into_iter();
    match (placed.next(), placed.next()) {
        (Some(source), Some(target)) => Ok(Ok((source, target))),
        // The loop pushes one placement per endpoint or returns early.
        _ => unreachable!("both endpoints placed"),
    }
}
