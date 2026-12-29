#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParityDecision {
    Within,
    OverBar,
    Reported,
}

impl ParityDecision {
    pub fn of(within_bar: Option<bool>, gap: f64, bar: f64) -> Self {
        match within_bar {
            Some(false) => Self::Reported,
            _ if gap <= bar => Self::Within,
            _ => Self::OverBar,
        }
    }
}
