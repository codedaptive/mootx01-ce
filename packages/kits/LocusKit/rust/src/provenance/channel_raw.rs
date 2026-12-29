use super::Channel;

impl Channel {
    pub fn raw_value(self) -> i64 {
        self as i64
    }

    /// Decode from a raw i64. Returns `Channel::UiTyped` (v0.6 default
    /// fallback) for unrecognised raw values (including reserved-gap
    /// raws 9–14 and 17–63).
    pub fn from_raw(v: i64) -> Channel {
        match v {
            0 => Channel::UiTyped,
            1 => Channel::UiVoiced,
            2 => Channel::McpAgent,
            3 => Channel::FileImport,
            4 => Channel::ApiGrounding,
            5 => Channel::FederationInbound,
            6 => Channel::DreamProposal,
            7 => Channel::DreamAssociation,
            8 => Channel::DreamMiningResult,
            15 => Channel::DeviceSensor,
            16 => Channel::ActuatorOutcome,
            _ => Channel::UiTyped,
        }
    }
}
