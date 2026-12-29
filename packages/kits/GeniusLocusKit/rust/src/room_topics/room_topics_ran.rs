use super::RoomTopicsStep;
use crate::signal_read::SignalReadError;

pub(crate) struct RoomTopicsRan {
    pub(crate) steps: Vec<RoomTopicsStep>,
    pub(crate) gave_way: bool,
    pub(crate) error: Option<SignalReadError>,
}
