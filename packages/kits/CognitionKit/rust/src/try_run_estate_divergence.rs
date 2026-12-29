//! EstateDivergence that resolves room names itself (twin of Swift
//! `EstateDivergenceLens.run`).

use std::collections::HashMap;

use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;
use locus_kit::filter::RecallFrame;

use crate::error::{RecipeRunError, SubstrateError};
use crate::estate_divergence_recipe::EstateDivergence;
use crate::room_divergence::room_divergence;
use crate::room_resolution::resolve_room_names;

/// Divergence between estate `handle_a` and estate `handle_b` over their room
/// distributions; the twin of Swift `EstateDivergenceLens.run`.
///
/// Recalls `handle_a`, then `handle_b`, each with a frame from `make_frame`; a
/// recall failure is a `SubstrateError` with operation `"recall"`. Either
/// estate empty ⇒ zero divergence, with no room name read. Otherwise each
/// estate's distinct parent node ids are resolved on its own handle, and each
/// drawer is keyed by its resolved room name, or by its parent node id when
/// the node is not resolved. A resolver failure is a `SubstrateError` with
/// operation `"try_resolve_drawer_node_names"`. Read-only.
pub fn try_run_estate_divergence<F: Fn() -> RecallFrame>(
    coord: &EstateCoordinator,
    handle_a: &EstateHandle,
    handle_b: &EstateHandle,
    make_frame: F,
    now: i64,
) -> Result<EstateDivergence, RecipeRunError> {
    let recall = |handle: &EstateHandle| -> Result<Vec<String>, SubstrateError> {
        let drawers = coord
            .recall(handle, make_frame(), now)
            .map_err(|e| SubstrateError::new("recall", format!("{e:?}")))?;
        Ok(drawers.into_iter().map(|d| d.parent_node_id).collect())
    };
    let a_ids = recall(handle_a)?;
    let b_ids = recall(handle_b)?;
    let resolve = |handle: &EstateHandle, ids: &[String]| {
        resolve_room_names(coord, handle, ids.iter().map(|s| Some(s.as_str())))
    };
    divergence_resolving(
        &a_ids,
        &b_ids,
        |ids| resolve(handle_a, ids),
        |ids| resolve(handle_b, ids),
    )
    .map_err(RecipeRunError::from)
}

/// Room divergence of two estates' parent node ids (one per drawer). Either
/// side empty ⇒ zero divergence with neither resolver called; otherwise each
/// resolver is called once on its own side's ids, and a drawer's key is its
/// resolved room name, or its parent node id when unresolved.
fn divergence_resolving<RA, RB>(
    a_ids: &[String],
    b_ids: &[String],
    resolve_a: RA,
    resolve_b: RB,
) -> Result<EstateDivergence, SubstrateError>
where
    RA: FnOnce(&[String]) -> Result<HashMap<String, (String, String)>, SubstrateError>,
    RB: FnOnce(&[String]) -> Result<HashMap<String, (String, String)>, SubstrateError>,
{
    if a_ids.is_empty() || b_ids.is_empty() {
        return Ok(room_divergence(a_ids, b_ids));
    }
    let a_names = resolve_a(a_ids)?;
    let b_names = resolve_b(b_ids)?;
    Ok(room_divergence(&room_keys(a_ids, &a_names), &room_keys(b_ids, &b_names)))
}

fn room_keys(ids: &[String], names: &HashMap<String, (String, String)>) -> Vec<String> {
    ids.iter()
        .map(|id| names.get(id).map_or_else(|| id.clone(), |(_, room)| room.clone()))
        .collect()
}

#[cfg(test)]
mod support;
#[cfg(test)]
mod tests;
