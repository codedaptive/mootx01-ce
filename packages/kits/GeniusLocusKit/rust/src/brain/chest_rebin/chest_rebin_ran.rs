use super::ChestRebinStep;
use crate::coordinator::GeniusLocusKitError;

pub(crate) struct ChestRebinRan {
    pub(crate) steps: Vec<ChestRebinStep>,
    pub(crate) gave_way: bool,
    pub(crate) error: Option<GeniusLocusKitError>,
}
