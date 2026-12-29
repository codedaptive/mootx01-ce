//! `FdcReclassifyMode::as_str`: the mode's wire spelling.
use super::fdc_reclassify_mode::FdcReclassifyMode;

impl FdcReclassifyMode {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::SuspectOnly => "suspectOnly",
            Self::All => "all",
        }
    }
}
