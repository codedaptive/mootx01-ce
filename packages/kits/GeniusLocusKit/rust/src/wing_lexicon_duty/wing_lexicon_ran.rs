use super::WingLexiconStep;
use crate::signal_read::SignalReadError;

pub(crate) struct WingLexiconRan {
    pub(crate) steps: Vec<WingLexiconStep>,
    pub(crate) gave_way: bool,
    pub(crate) error: Option<SignalReadError>,
    pub(crate) budget: usize,
}
