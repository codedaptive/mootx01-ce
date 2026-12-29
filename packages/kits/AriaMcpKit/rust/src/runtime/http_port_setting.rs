use super::HttpPortRefusal;

/// The HTTP port setting: unset, a valid TCP port, or a refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HttpPortSetting {
    Unset,
    Port(u16),
    Refused(HttpPortRefusal),
}
