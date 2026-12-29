//! `active_dataset_handle`: the active handle drawer and decoded content of a dataset.

use uuid::Uuid;

use crate::estate_registry::OpenEstate;

use locus_kit::dataset_handle::DatasetHandleContent;

pub(super) fn active_dataset_handle(
    open: &OpenEstate,
    dataset_id: Uuid,
) -> Result<(locus_kit::drawer::Drawer, DatasetHandleContent), String> {
    let coord = open.coord.lock().map_err(|_| "dataset coordinator unavailable".to_owned())?;
    let estate = coord.estate_for(&open.handle).map_err(|_| "dataset estate unavailable".to_owned())?;
    let drawer = estate.resolve_active_dataset_handle(dataset_id)
        .map_err(|_| "dataset handle unavailable".to_owned())?;
    let content = DatasetHandleContent::decode(&drawer.content)
        .map_err(|_| "dataset handle unavailable".to_owned())?;
    (content.dataset_id == dataset_id).then_some((drawer, content))
        .ok_or_else(|| "dataset handle unavailable".to_owned())
}
