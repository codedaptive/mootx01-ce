// estate_preference_value.rs: the states of an estate preference and their stored strings.

/// The states of an estate preference. On/off switches use `On` and `Off`;
/// the `fact_extractor` key uses `Nuextract` and `Apple`. Round-trips through
/// `as_str` / `from_str`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum EstatePreferenceValue {
    /// The switch is enabled. Default for the five seeded switches when absent.
    #[default]
    On,
    /// The switch is disabled; the consumer of that key skips its work.
    Off,
    /// Use the NuExtract model for fact extraction. Default for `FactExtractor`.
    Nuextract,
    /// Use the Apple on-device model for fact extraction.
    Apple,
}

impl EstatePreferenceValue {
    /// The stored string for this value.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::On => "on",
            Self::Off => "off",
            Self::Nuextract => "nuextract",
            Self::Apple => "apple",
        }
    }

    /// Decode a stored string. Returns `None` for unrecognised values;
    /// callers fall back to `key.default_value()`.
    #[allow(clippy::should_implement_trait)]
    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "on" => Some(Self::On),
            "off" => Some(Self::Off),
            "nuextract" => Some(Self::Nuextract),
            "apple" => Some(Self::Apple),
            _ => None,
        }
    }
}
