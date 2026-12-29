//! commands/recall_settings/recall_setting_kind.rs — `RecallSettingKind`, which recall setting a command addresses.

/// Which setting the command addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecallSettingKind {
    Effort,
    CandidatePick,
}
