use crate::signal_read::{signal_underlying, SignalReadError};
use crate::EstateCoordinator;
use locus_kit::drawer::Drawer;
use locus_kit::estate::Estate;

pub(crate) fn wing_lexicon_eligible_in(estate: &Estate, wing_id: &str, max_documents: usize)
    -> Result<Vec<Drawer>, SignalReadError> {
    let wing_uuid = uuid::Uuid::parse_str(wing_id).map_err(|_| SignalReadError::Underlying("invalid wing ID".into()))?;
    let nodes = estate.node_store().ok_or_else(|| SignalReadError::Underlying("no node store".into()))?;
    let wing_name = nodes.get_node(wing_uuid).map_err(signal_underlying)?
        .filter(|n| n.depth == 1 && n.tombstoned_hlc.is_none())
        .map(|n| n.display_name)
        .ok_or_else(|| SignalReadError::Underlying("invalid wing ID".into()))?;
    let mut drawers = estate.drawers_in_wing(&wing_name)
        .map_err(signal_underlying)?;
    drawers.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(drawers.into_iter().filter(EstateCoordinator::wing_lexicon_admits).take(max_documents + 1).collect())
}
